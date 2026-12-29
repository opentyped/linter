import { type ReactNode, useState } from 'react';

import {
  Filters,
  GroupTitle,
  LibrarySidebar,
  ReviewBadge,
  RunFilter,
  StatusFilter,
} from '@/_components/library';
import { annotationsSearch, IntentResults, SearchBox, useSearch } from '@/_components/search';

import { type Annotation, locationOf } from '../model';

export function useFilter(data?: Annotation[], run?: number) {
  const [picked, setRun] = useState<number>();
  const [stale, filter] = useState(false);
  const scope = run ?? picked;
  const scoped = scope ? (data?.filter((row) => row.workflow_id === scope) ?? []) : (data ?? []);
  const review = scoped.filter((row) => row.stale);
  const visible = stale ? review : scoped;
  const intent = useSearch(annotationsSearch, data && visible, stale, scope);
  const { query, search } = intent;
  const grouped = [...Map.groupBy(visible, (row) => row.group)].sort(([a], [b]) =>
    a.localeCompare(b),
  );
  const groups = query && !intent.results ? localGroups(grouped, query) : grouped;
  const matches = intent.ranked ?? groups.flatMap(([, rows]) => rows);

  function current(id?: number) {
    // Typing in the list should not fetch a different target for each keystroke.
    if (!stale) return id ?? grouped[0]?.[1][0]?.id;
    if (intent.active && !intent.results) return id;
    if (id && matches.some((row) => row.id === id)) return id;
    return matches[0]?.id;
  }

  function next(id?: number) {
    const index = matches.findIndex((row) => row.id === id);
    const following = matches[index + 1] ?? matches[0];
    return following?.id === id ? undefined : following?.id;
  }

  return {
    groups,
    matches,
    search,
    intent,
    stale,
    filter,
    current,
    next,
    all: scoped.length,
    count: review.length,
    picked,
    setRun: run ? undefined : setRun,
  };
}

function localGroups(groups: [string, Annotation[]][], query: string) {
  return groups.flatMap(([name, rows]) => {
    const filtered = rows.filter((row) =>
      [row.group, locationOf(row), row.note, row.id].join(' ').toLowerCase().includes(query),
    );
    return filtered.length ? [[name, filtered] as const] : [];
  });
}

type Props = {
  data?: Annotation[];
  children?: ReactNode;
  selected?: number;
  filters: ReturnType<typeof useFilter>;
  open: (id: number) => void;
};

export function List({ data, selected, open, children, filters }: Props) {
  const { groups, intent, stale, filter, all, count, picked, setRun } = filters;
  return (
    <LibrarySidebar label="Annotations by group">
      {children}
      <SearchBox state={intent} />
      {data && (
        <Filters>
          {setRun && <RunFilter rows={data} run={picked} setRun={setRun} />}
          <StatusFilter {...{ all, count, stale }} setStale={filter} />
        </Filters>
      )}
      <div className="docs-list">
        {intent.active ? (
          <IntentResults state={intent} openAnnotation={open} selected={selected} />
        ) : (
          <Groups {...{ data, selected, open, groups }} />
        )}
      </div>
    </LibrarySidebar>
  );
}

function Groups({
  data,
  selected,
  open,
  groups,
}: Pick<Props, 'data' | 'selected' | 'open'> & { groups: Props['filters']['groups'] }) {
  if (data && !groups.length)
    return <small>{data.length ? 'No matching annotations.' : 'No annotations yet.'}</small>;
  return groups.map(([name, rows]) => (
    <details key={name} open>
      <GroupTitle name={name} count={rows.length} literal />
      {rows.map((row) => (
        <button
          key={row.id}
          type="button"
          className="docs-item"
          title={locationOf(row)}
          aria-current={selected === row.id}
          onClick={() => {
            open(row.id);
          }}
        >
          <span className="docs-row">
            <span className="docs-grow">{locationOf(row, true)}</span>
            {row.stale && <ReviewBadge />}
          </span>
          <small>{row.stale ? row.path : row.note}</small>
        </button>
      ))}
    </details>
  ));
}
