import { Alert, Button, TextField } from '@mui/material';
import { useCallback, useState } from 'react';

import { useResource } from '@/store/app';

import { Loading, progress } from '../loading';
import {
  type Catalog,
  description,
  type Document,
  type Kind,
  matchSummary,
  records,
  type RunSummary,
  searchByIntent,
  searchCatalog,
} from './model';
import { CatalogLabel } from './picker';
import * as S from './styles';

export type View = Kind | 'run';

type Props = {
  catalog: Catalog;
  view: View;
  runs: RunSummary[];
  selected?: string | number;
  pick: (id?: string | number, group?: string) => void;
};

export function Library(props: Props) {
  const { view, pick } = props;
  const [search, set] = useState('');
  const [attempt, request] = useState(0);
  const query = search.trim();
  const intent = view === 'skill' || view === 'task';
  const action = intent && (
    <Button
      type="submit"
      disabled={!query}
      aria-label={searchByIntent}
      title={searchByIntent + ' (Enter)'}
    >
      By intent
    </Button>
  );
  return (
    <>
      <form
        onSubmit={(e) => {
          e.preventDefault();
          if (intent && query) request((n) => n + 1);
        }}
      >
        <TextField
          fullWidth
          size="small"
          type="search"
          label={'Search ' + view + 's'}
          value={search}
          slotProps={{ input: { endAdornment: action } }}
          onChange={(e) => {
            set(e.target.value);
            request(0);
          }}
        />
      </form>
      {view !== 'run' && (
        <Button
          variant="outlined"
          onClick={() => {
            pick();
          }}
        >
          + New {view}
        </Button>
      )}
      {intent && attempt ? (
        <Matches {...props} kind={view} query={query} attempt={attempt} />
      ) : (
        <Groups {...props} query={query.toLowerCase()} />
      )}
    </>
  );
}

type EntryProps = Pick<Props, 'selected' | 'pick'> & {
  id: string | number;
  label: string;
  title: string;
  summary: string;
  detail?: string;
};

function Entry({ id, label, title, summary, detail, selected, pick }: EntryProps) {
  return (
    <S.Entry
      title={title}
      aria-label={typeof id === 'string' && id !== label ? id : undefined}
      aria-current={id === selected}
      onClick={() => {
        if (id !== selected || typeof id === 'number') pick(id);
      }}
    >
      {summary ? (
        <CatalogLabel>
          {label}
          <small>{summary}</small>
        </CatalogLabel>
      ) : (
        label
      )}
      {detail && <small>{detail}</small>}
    </S.Entry>
  );
}

type SearchProps = Pick<Props, 'catalog' | 'selected' | 'pick'> & {
  kind: Kind;
  query: string;
  attempt: number;
};

function Matches({ catalog, kind, query, attempt, selected, pick }: SearchProps) {
  const load = useCallback(
    (signal: AbortSignal) => searchCatalog(kind, query, signal),
    [kind, query],
  );
  const { data, error } = useResource(load, attempt);
  if (error) return <Alert severity="error">{error}</Alert>;
  if (!data) return <Loading label={progress.catalogSearch} inline />;
  const ids = new Set(records(catalog, kind).map((item) => item.id));
  const matches = data.matches.filter((item) => item.kind === kind && ids.has(item.id));
  return (
    <S.List>
      <S.Group role="status">{matchSummary({ ...data, matches })}</S.Group>
      {matches.map(({ id, description, excerpt }) => (
        <Entry
          key={id}
          {...{ id, selected, pick }}
          label={id}
          summary={description}
          title={excerpt ?? description}
        />
      ))}
    </S.List>
  );
}

function Groups({ catalog, view, runs, selected, pick, query }: Props & { query: string }) {
  const source = view === 'run' ? runs : records(catalog, view);
  const rows = source
    .map(libraryRow)
    .filter(({ id, label, detail, summary }) =>
      [id, label, detail, summary].join(' ').toLowerCase().includes(query),
    );
  const groups = Map.groupBy(rows, (row) => row.group);
  return (
    <S.List>
      {!rows.length && (
        <p role="status">
          {query
            ? 'No matches'
            : view === 'run'
              ? 'Start a run from a saved workflow.'
              : 'No ' + view + 's yet'}
        </p>
      )}
      {[...groups].map(([group, items]) => (
        <div key={group}>
          {group && (
            <S.Group>
              <strong>{group}</strong> {items.length}
              <button
                aria-label={'New ' + view + ' in ' + group}
                title={'New ' + view + ' in ' + group}
                onClick={() => {
                  pick(undefined, group);
                }}
              >
                +
              </button>
            </S.Group>
          )}
          {items.map(({ id, label, detail, summary }) => (
            <Entry
              key={id}
              {...{ id, label, detail, selected, pick }}
              title={summary}
              summary={query && summary}
            />
          ))}
        </div>
      ))}
    </S.List>
  );
}

function libraryRow(item: Document | RunSummary) {
  if ('status' in item)
    return {
      id: item.id,
      label: '#' + String(item.id) + ' · ' + item.name,
      group: '',
      summary: '',
      detail:
        item.status === 'superseded'
          ? 'Archived'
          : item.status === 'complete'
            ? 'Complete'
            : item.status,
    };
  const [group, label] = item.id.split('/');
  return {
    id: item.id,
    group: label ? (group ?? '') : '',
    label: label ?? item.id,
    summary: description(item),
    detail:
      'steps' in item ? `${item.steps.length} stage${item.steps.length === 1 ? '' : 's'}` : '',
  };
}
