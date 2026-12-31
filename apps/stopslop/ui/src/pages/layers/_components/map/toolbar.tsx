import styled from '@emotion/styled';
import Issue from '@mui/icons-material/ErrorOutlineOutlined';
import Refresh from '@mui/icons-material/Refresh';
import Search from '@mui/icons-material/Search';
import Button from '@mui/material/Button';
import IconButton from '@mui/material/IconButton';
import { type ReactNode, type Ref, useMemo } from 'react';

import { issueEntries } from '@/_components/report';
import type { Problem, Repo } from '@/api';

import { type Filters, Legend } from './legend';
import type { Unit, View } from './units';

const Toolbar = styled.header`
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 8px;
  padding: 10px 16px;
  background: var(--surface);
  border-bottom: 1px solid var(--line);
  h1 {
    font-size: 17px;
    letter-spacing: -0.3px;
    margin-right: 6px;
  }
  .summary {
    color: var(--soft);
    font-variant-numeric: tabular-nums;
    margin-right: 8px;
  }
  [role='group'] {
    display: flex;
    background: var(--plane);
    border-radius: 7px;
    padding: 3px;
  }
  [role='group'] button {
    padding: 5px 11px;
    color: var(--soft);
    font: inherit;
    font-weight: 500;
    background: none;
    border-radius: 5px;
    cursor: pointer;
    border: 0;
  }
  [role='group'] button:hover {
    color: var(--accent);
  }
  [role='group'] button[aria-pressed='true'] {
    background: var(--surface);
    color: var(--ink);
    box-shadow: 0 1px 3px color-mix(in srgb, var(--ink) 18%, transparent);
  }
  .filter,
  .issues,
  .refresh {
    color: var(--soft);
    min-height: 34px;
    font-size: 13px;
  }
  .filter[aria-expanded='true'],
  .issues[aria-expanded='true'] {
    color: var(--accent);
    background: var(--selected);
  }
  .issues[data-errors='true'] svg {
    color: var(--critical);
  }
  .issues small {
    margin-left: 4px;
  }
  label {
    display: flex;
    align-items: center;
    margin-left: auto;
    gap: 6px;
    width: clamp(185px, 20vw, 340px);
    height: 34px;
    border-radius: 7px;
    border: 1px solid var(--line);
    padding-inline: 9px;
    color: var(--soft);
    background: var(--plane);
  }
  label:focus-within {
    border-color: var(--focus);
    background: var(--surface);
  }
  label input {
    border: none;
    box-shadow: none;
    outline: none;
    width: 100%;
    min-width: 0;
    padding: 0;
    color: var(--ink);
    font: inherit;
    background: transparent;
    &::placeholder {
      color: var(--soft);
    }
  }
  @container (max-width: 1210px) {
    .summary {
      display: none;
    }
  }
  @container (max-width: 900px) {
    padding: 8px 10px;
    gap: 5px;
    label {
      order: 1;
      flex: 1 1 190px;
    }
  }
  @container (max-width: 690px) {
    h1 {
      display: none;
    }
    .issues {
      margin-left: auto;
    }
    label {
      flex-basis: 100%;
    }
  }
  @container (max-width: 570px) {
    [role='group'] button {
      padding-inline: 7px;
    }
    .filter {
      margin-left: auto;
    }
    label {
      min-width: 0;
      flex-basis: 45%;
      input {
        text-overflow: ellipsis;
      }
    }
    .issues {
      order: 2;
    }
  }
  @container (max-width: 490px) {
    .filter {
      min-width: 34px;
      padding-inline: 5px;
      .MuiButton-startIcon {
        margin: 0;
      }
      .filter-label {
        position: absolute;
        width: 1px;
        height: 1px;
        overflow: hidden;
        clip-path: inset(50%);
      }
    }
    [role='group'] {
      max-width: 100%;
    }
    [role='group'] button {
      padding-inline: 5px;
      font-size: 12px;
    }
    .issues .MuiButton-startIcon {
      display: none;
    }
  }
`;

type Props = {
  checkNote: ReactNode;
  repo: Repo;
  visible: Unit[];
  problems: Problem[] | null;
  by: View;
  onBy: (by: View) => void;
  filters: Filters;
  query: string;
  input: Ref<HTMLInputElement>;
  onQuery: (query: string) => void;
  onEnter: () => void;
  onReload: () => void;
  onIssues: () => void;
  issues: boolean;
};

const GROUPINGS: [View, string][] = [
  ['levels', 'Levels'],
  ['package', 'Packages'],
  ['cluster', 'Clusters'],
];

export function MapToolbar(props: Props) {
  const { by, onBy, repo, visible, filters, input, query, onEnter, onQuery, onReload } = props;
  const findLabel = by === 'levels' ? 'Find unit or file' : 'Find file or layer';
  const counts = useMemo(() => {
    if (by === 'levels') {
      const count = visible.length;
      const ranks = new Set(visible.map((unit) => unit.rank)).size;
      return `${count.toLocaleString()} ${count === 1 ? 'unit' : 'units'} · ${ranks} ${ranks === 1 ? 'rank' : 'ranks'}`;
    }
    const code = repo.files.filter((file) => !file.test);
    const packages = new Set(code.map((file) => file.home));
    return [code.length, packages.size, repo.clusters.length]
      .map(
        (n, i) =>
          `${n.toLocaleString()} ${['source file', 'package', 'cluster'][i] ?? ''}${n === 1 ? '' : 's'}`,
      )
      .join(' · ');
  }, [repo, by, visible]);
  return (
    <Toolbar>
      <h1 title={repo.name}>Layers</h1>
      <span className="summary" title="Excludes test files">
        {counts}
      </span>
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
      <Legend {...filters} />
      <label>
        <Search fontSize="small" />
        <input
          type="search"
          placeholder={findLabel}
          aria-label={findLabel}
          ref={input}
          value={query}
          onChange={(event) => {
            onQuery(event.target.value);
          }}
          onKeyDown={(event) => {
            if (event.key === 'Enter' && !event.nativeEvent.isComposing) onEnter();
          }}
        />
      </label>
      <Issues {...props} />
      <IconButton title="Refresh map and issues" className="refresh" onClick={onReload}>
        <Refresh fontSize="small" />
      </IconButton>
    </Toolbar>
  );
}

function Issues({ problems, checkNote, issues, onIssues }: Props) {
  const count = useMemo(() => problems && issueEntries(problems).length, [problems]);
  if (count === null) return null;
  return (
    <Button
      className="issues"
      startIcon={<Issue />}
      aria-expanded={issues}
      onClick={onIssues}
      data-errors={count > 0}
    >
      {count.toLocaleString()} {count === 1 ? 'issue' : 'issues'}
      {checkNote}
    </Button>
  );
}
