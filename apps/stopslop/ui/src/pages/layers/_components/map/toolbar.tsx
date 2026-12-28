import styled from '@emotion/styled';
import type { ReactNode } from 'react';

import type { Problem, Repo } from '@/api';

import type { Grouping } from './tree';

const Toolbar = styled.header`
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 24px;
  padding: 10px 16px;
  background: var(--surface);
  border-bottom: 1px solid var(--line);
  h1 {
    font-size: 15px;
  }
  dl {
    display: flex;
    gap: 20px;
  }
  dl div {
    display: flex;
    flex-direction: row-reverse;
    gap: 5px;
  }
  dt {
    color: var(--soft);
  }
  dd {
    font-weight: 600;
  }
  .bad dd::before {
    color: var(--critical);
    content: '▲ ';
  }
  .tools {
    display: flex;
    gap: 8px;
    margin-left: auto;
  }
  [role='group'] {
    display: flex;
  }
  [role='group'] button:first-of-type {
    border-radius: 6px 0 0 6px;
  }
  [role='group'] button:last-of-type {
    border-left: 0;
    border-radius: 0 6px 6px 0;
  }
  [role='group'] button[aria-pressed='true'] {
    background: var(--ink);
    color: var(--surface);
  }

  @media (max-width: 980px) {
    &,
    dl,
    .tools {
      gap: 6px;
      flex-wrap: wrap;
    }
  }
  @media (max-width: 740px) {
    dl,
    h1 {
      display: none;
    }
    .tools {
      margin: 0;
    }
  }
`;

type Props = {
  checkNote: ReactNode;
  repo: Repo;
  problems: Problem[] | null;
  by: Grouping;
  onBy: (by: Grouping) => void;
  query: string;
  onQuery: (query: string) => void;
  onReload: () => void;
};

const GROUPINGS: [Grouping, string][] = [
  ['package', 'Packages'],
  ['cluster', 'Clusters'],
];

export function MapToolbar({
  repo,
  problems,
  checkNote,
  by,
  onBy,
  query,
  onQuery,
  onReload,
}: Props) {
  // Tests are left out, as the map leaves them out.
  const code = repo.files.filter((file) => !file.test);
  const packages = new Set(code.map((file) => file.home));
  return (
    <Toolbar>
      <h1>{repo.name}</h1>
      <dl>
        {problems && (
          <Count
            label={
              <>
                {problems.length === 1 ? 'problem' : 'problems'}
                {checkNote}
              </>
            }
            value={problems.length}
            bad={problems.length > 0}
          />
        )}
        <Count label="packages" value={packages.size} />
        <Count label="files, tests aside" value={code.length} />
        <Count label="clusters" value={repo.clusters.length} />
      </dl>
      <div className="tools">
        <div role="group" aria-label="Group files by">
          {GROUPINGS.map(([one, label]) => (
            <button
              key={one}
              aria-pressed={one === by}
              onClick={() => {
                onBy(one);
              }}
            >
              {label}
            </button>
          ))}
        </div>
        <input
          type="search"
          placeholder="Find a file"
          aria-label="Find a file"
          value={query}
          onChange={(event) => {
            onQuery(event.target.value);
          }}
        />
        <button onClick={onReload}>Look again</button>
      </div>
    </Toolbar>
  );
}

function Count({ label, value, bad = false }: { label: ReactNode; value: number; bad?: boolean }) {
  return (
    <div className={bad ? 'bad' : undefined}>
      <dt>{label}</dt>
      <dd>{value.toLocaleString()}</dd>
    </div>
  );
}
