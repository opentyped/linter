import { type ReactNode, useState } from 'react';

import {
  Filters,
  GroupTitle,
  LibrarySidebar,
  type LibraryStatus,
  ReviewBadge,
  RunFilter,
  StatusFilter,
} from '@/_components/library';
import { annotationsSearch, IntentResults, SearchBox, useSearch } from '@/_components/search';
import { unavailableTargets } from '@/api/http';

import { type Annotation, locationOf } from '../model';

export function useFilter(
  data: Annotation[] | undefined,
  run: number | undefined,
  status: LibraryStatus,
  setStatus: (value: LibraryStatus) => void,
) {
  const [picked, setRun] = useState<number>();
  const stale = status === 'review';
  const unavailable = status === unavailableTargets;
  const scope = run ?? picked;
  const scoped = data?.filter((row) => !picked || row.workflow_id === picked) ?? [];
  const active = scoped.filter((row) => !row.unavailable);
  const review = active.filter((row) => row.stale);
  const visible = unavailable ? scoped.filter((row) => row.unavailable) : stale ? review : active;
  const intent = useSearch(annotationsSearch, data && visible, status, scope);
  const { query, search } = intent;
  const grouped = [...Map.groupBy(visible, (row) => row.group)].sort(([a], [b]) =>
    a.localeCompare(b),
  );
  const groups = query && !intent.results ? localGroups(grouped, query) : grouped;
  const matches = intent.ranked ?? groups.flatMap(([, rows]) => rows);

  function current(requested?: number, linked?: Annotation) {
    const id = linked && !!linked.unavailable === unavailable ? linked.id : requested;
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
    rows: data,
    groups,
    matches,
    search,
    intent,
    stale,
    status,
    setStatus,
    current,
    next,
    all: active.length,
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
  const { intent, status, setStatus, all, count, picked, setRun } = filters;
  return (
    <LibrarySidebar label="Annotations by group">
      {children}
      <SearchBox state={intent} />
      {filters.rows && (
        <Filters>
          {setRun && <RunFilter rows={filters.rows} run={picked} setRun={setRun} />}
          <StatusFilter {...{ all, count, status, setStatus }} recovery />
        </Filters>
      )}
      <div className="docs-list">
        {intent.active ? (
          <IntentResults state={intent} openAnnotation={open} selected={selected} />
        ) : (
          data && <Groups {...{ data, selected, open, filters }} />
        )}
      </div>
    </LibrarySidebar>
  );
}

function Groups({ data, selected, open, filters }: Props) {
  const { groups, status } = filters;
  if (!groups.length && status === unavailableTargets)
    return <small>No unavailable annotations match this view.</small>;
  if (!groups.length)
    return <small>{data?.length ? 'No matching annotations.' : 'No annotations yet.'}</small>;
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
