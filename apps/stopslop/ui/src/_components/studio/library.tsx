import { Alert, Button, TextField } from '@mui/material';

import { Loading, progress } from '../loading';
import {
  type Catalog,
  description,
  type Document,
  type Kind,
  matchSummary,
  originLabel,
  originOf,
  records,
  searchByIntent,
  skillTags,
} from './model';
import { CatalogItem, catalogTitle } from './picker';
import { TagFilter, useCatalogSearch } from './search';
import * as S from './styles';
import { readableName } from './workflow';

export type View = Kind | 'run';

type Props = {
  catalog: Catalog;
  view: Kind;
  selected?: string | number;
  pick: (id?: string | number, group?: string) => void;
};

export function Library(props: Props) {
  const { catalog, view, pick } = props;
  const search = useCatalogSearch(view, records(catalog, view));
  const { query, tag, filter } = search;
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
          if (intent) search.submit();
        }}
      >
        <TextField
          fullWidth
          size="small"
          type="search"
          label={'Search ' + view + 's'}
          value={search.text}
          slotProps={{ input: { endAdornment: action } }}
          onChange={(e) => {
            search.change(e.target.value);
          }}
        />
      </form>

      {view === 'skill' && <TagFilter {...{ tag, filter }} />}
      <Button
        variant="outlined"
        onClick={() => {
          pick();
        }}
      >
        + New {view}
      </Button>

      <Entries {...props} search={search} />
    </>
  );
}

type EntryProps = Pick<Props, 'selected' | 'pick'> & {
  kind: Kind;
  id: string;
  label: string;
  name?: string;
  title: string;
  summary: string;
  tags: string[];
  detail?: string;
};

function Entry(props: EntryProps) {
  const { kind, id, name, label, title, summary, tags, detail, selected, pick } = props;
  const short = !name && id !== label;
  const inline = kind === 'skill' && name;
  const side = inline ? undefined : detail;
  return (
    <S.Entry
      title={title}
      aria-label={short ? id : undefined}
      aria-description={short ? [detail, ...tags].filter(Boolean).join(' · ') : undefined}
      aria-current={id === selected}
      onClick={() => {
        if (id !== selected) pick(id);
      }}
    >
      <CatalogItem
        label={name ?? label}
        id={name ? id : undefined}
        detail={inline ? detail : undefined}
        summary={summary}
        tags={tags}
      />
      {side && <small>{side}</small>}
    </S.Entry>
  );
}

type SearchProps = Props & { search: ReturnType<typeof useCatalogSearch> };

function Entries(props: SearchProps) {
  const { catalog, view: kind, selected, pick, search } = props;
  const { results, error, pending } = search;
  if (error) return <Alert severity="error">{error}</Alert>;
  if (pending) return <Loading label={progress.catalogSearch} inline />;
  if (!results) return <Groups {...props} />;
  return (
    <S.List>
      <S.Group role="status">{matchSummary(results)}</S.Group>
      {results.matches.map(({ id, description: summary, excerpt, item }) => (
        <Entry
          key={id}
          {...{ kind, id, selected, pick }}
          name={catalogTitle(item)}
          label={id}
          tags={skillTags(item)}
          detail={libraryDetail(catalog, kind, item)}
          summary={'body' in item && item.description?.trim() ? item.description : summary}
          title={excerpt ?? summary}
        />
      ))}
    </S.List>
  );
}

function Groups({ catalog, view, selected, pick, search }: SearchProps) {
  const query = search.query.toLowerCase();
  const rows = search.available
    .map((item) => libraryRow(item, libraryDetail(catalog, view, item)))
    .filter(({ id, label, name, detail, summary, tags }) =>
      [id, name ?? label, detail, summary, ...tags].join(' ').toLowerCase().includes(query),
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
          {items.map(({ id, label, name, detail, summary, tags, showSummary }) => (
            <Entry
              key={id}
              kind={view}
              {...{ id, label, name, detail, tags, selected, pick }}
              title={summary}
              summary={query || showSummary ? summary : ''}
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
    label: label ?? readableName(item.id),
    name: catalogTitle(item),
    tags: skillTags(item),
    showSummary: 'body' in item && item.description?.trim(),
    summary: description(item),
    detail,
  };
}

function libraryDetail(catalog: Catalog, kind: Kind, item: Document) {
  const origin = originOf(catalog, kind, item.id);
  const preload = 'body' in item && item.preload;
  return [origin && originLabel[origin], preload && 'Preload'].filter(Boolean).join(' · ');
}
