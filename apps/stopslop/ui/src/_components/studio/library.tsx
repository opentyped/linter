import { Alert, Button, TextField } from '@mui/material';
import { useCallback, useState } from 'react';

import { useResource } from '@/store/app';

import { Loading, progress } from '../loading';
import {
  type Catalog,
  description,
  type Document,
  isTask,
  type Kind,
  matchSummary,
  originLabel,
  originOf,
  records,
  searchByIntent,
  searchCatalog,
} from './model';
import { CatalogItem } from './picker';
import * as S from './styles';
import { readableName, taskTitle } from './workflow';

export type View = Kind | 'run';

type Props = {
  catalog: Catalog;
  view: Kind;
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

      <Button
        variant="outlined"
        onClick={() => {
          pick();
        }}
      >
        + New {view}
      </Button>

      {intent && attempt ? (
        <Matches {...props} kind={view} query={query} attempt={attempt} />
      ) : (
        <Groups {...props} query={query.toLowerCase()} />
      )}
    </>
  );
}

type EntryProps = Pick<Props, 'selected' | 'pick'> & {
  kind: Kind;
  id: string;
  label: string;
  title: string;
  summary: string;
  detail?: string;
};

function Entry({ kind, id, label, title, summary, detail, selected, pick }: EntryProps) {
  const task = kind === 'task';
  return (
    <S.Entry
      title={title}
      aria-label={!task && id !== label ? id : undefined}
      aria-description={kind === 'skill' && id !== label ? detail : undefined}
      aria-current={id === selected}
      onClick={() => {
        if (id !== selected) pick(id);
      }}
    >
      {task || summary ? (
        <CatalogItem label={label} id={task ? id : undefined} summary={summary} />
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
  const items = new Map(records(catalog, kind).map((item) => [item.id, item]));
  const matches = data.matches.flatMap((match) => {
    const item = items.get(match.id);
    return match.kind === kind && item ? [{ ...match, item }] : [];
  });
  return (
    <S.List>
      <S.Group role="status">{matchSummary({ ...data, matches })}</S.Group>
      {matches.map(({ id, description, excerpt, item }) => (
        <Entry
          key={id}
          {...{ kind, id, selected, pick }}
          label={isTask(item) ? taskTitle(item) : id}
          detail={libraryDetail(catalog, kind, item)}
          summary={description}
          title={excerpt ?? description}
        />
      ))}
    </S.List>
  );
}

function Groups({ catalog, view, selected, pick, query }: Props & { query: string }) {
  const source = records(catalog, view);
  const rows = source
    .map((item) => libraryRow(item, libraryDetail(catalog, view, item)))
    .filter(({ id, label, detail, summary }) =>
      [id, label, detail, summary].join(' ').toLowerCase().includes(query),
    );
  const groups = Map.groupBy(rows, (row) => row.group);
  return (
    <S.List>
      {!rows.length && <p role="status">{query ? 'No matches' : 'No ' + view + 's yet'}</p>}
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
              kind={view}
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

function libraryRow(item: Document, detail?: string) {
  const [group, label] = item.id.split('/');
  return {
    id: item.id,
    group: label ? (group ?? '') : '',
    label: isTask(item) ? taskTitle(item) : (label ?? readableName(item.id)),
    summary: description(item),
    detail,
  };
}

function libraryDetail(catalog: Catalog, kind: Kind, item: Document) {
  const origin = originOf(catalog, kind, item.id);
  const preload = 'body' in item && item.preload;
  return [origin && originLabel[origin], preload && 'Preload'].filter(Boolean).join(' · ');
}
