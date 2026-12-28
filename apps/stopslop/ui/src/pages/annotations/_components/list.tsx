import { type ReactNode, useState } from 'react';

import { GroupTitle, LibrarySidebar, ReviewBadge, StatusFilter } from '@/_components/library';

import { type Annotation, locationOf } from '../model';

export function useFilter(data?: Annotation[]) {
  const [search, setSearch] = useState('');
  const [stale, filter] = useState(false);
  const query = search.trim().toLowerCase();
  const filtered =
    data?.filter(
      (row) =>
        (!stale || row.stale) &&
        [row.group, locationOf(row), row.note, row.id].join(' ').toLowerCase().includes(query),
    ) ?? [];

  const groups = [...Map.groupBy(filtered, (row) => row.group)].sort(([a], [b]) =>
    a.localeCompare(b),
  );
  const matches = groups.flatMap(([, rows]) => rows);

  function current(id?: number) {
    if (id && (!stale || matches.some((row) => row.id === id))) return id;
    return matches[0]?.id;
  }

  function next(id?: number) {
    const index = matches.findIndex((row) => row.id === id);
    const following = matches[index + 1] ?? matches[0];
    return following?.id === id ? undefined : following?.id;
  }

  return { groups, matches, search, setSearch, stale, filter, current, next };
}

type Props = {
  data?: Annotation[];
  children?: ReactNode;
  selected?: number;
  filters: ReturnType<typeof useFilter>;
  open: (id: number) => void;
};

export function List({ data, selected, open, children, filters }: Props) {
  const { groups, search, setSearch, stale, filter } = filters;
  return (
    <LibrarySidebar label="Annotations by group">
      {children}
      <div className="docs-row">
        <input
          aria-label="Search annotations"
          placeholder="Search annotations"
          type="search"
          value={search}
          onChange={(event) => {
            setSearch(event.target.value);
          }}
        />
      </div>
      {data && (
        <StatusFilter
          all={data.length}
          count={data.filter((row) => row.stale).length}
          stale={stale}
          setStale={filter}
        />
      )}
      <div className="docs-list">
        {data && !groups.length && (
          <small>{data.length ? 'No matching annotations.' : 'No annotations yet.'}</small>
        )}
        {groups.map(([name, rows]) => (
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
                  <span className="docs-grow">
                    {row.path.split('/').at(-1)} · {row.start_line}
                    {row.start_line !== row.end_line && '–' + String(row.end_line)}
                  </span>
                  {row.stale && <ReviewBadge />}
                </span>
                <small>{row.stale ? row.path : row.note}</small>
              </button>
            ))}
          </details>
        ))}
      </div>
    </LibrarySidebar>
  );
}
