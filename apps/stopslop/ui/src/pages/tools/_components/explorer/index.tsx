import Back from '@mui/icons-material/ArrowBack';
import Folder from '@mui/icons-material/FolderOpen';
import Alert from '@mui/material/Alert';
import Button from '@mui/material/Button';
import { useEffect, useRef, useState } from 'react';

import { Loading, type LoadingLabel, progress } from '@/_components/loading';
import { code, type Go, type Mode, type Page, type Query, read, title } from '@/api/code';

import { Results } from './results';
import * as S from './styles';

export { isCode, toolOrder } from '@/api/code';

function number(data: FormData, key: string) {
  const value = data.get(key);
  return value ? Number(value) : undefined;
}

function formQuery(mode: Mode, data: FormData): Query {
  const text = (name: string) => {
    const value = data.get(name);
    return typeof value === 'string' ? value.trim() : '';
  };
  if (mode === code.search)
    return {
      mode,
      query: text('query'),
      within: text('within') || undefined,
      limit: number(data, 'limit'),
    };
  const targets = text('targets')
    .split(/[\n,]+/)
    .map((t) => t.trim())
    .filter(Boolean);
  const depth = number(data, 'depth');
  if (mode === code.outline) return { mode, targets, depth, kind: text('kind') || undefined };
  return { mode, targets, depth };
}

type FormProps = {
  previous?: Query;
  mode: Mode;
  go: Go;
  selected: string[];
  pending?: Query;
  opening: boolean;
};

function SearchFields({ previous }: { previous?: Query }) {
  const prior = previous?.mode === code.search ? previous : undefined;
  return (
    <>
      <input
        type="search"
        required
        name="query"
        defaultValue={prior?.query}
        aria-label="Search code"
        placeholder="Search code by name or text, e.g. entrypoint"
      />
      <input
        name="within"
        defaultValue={prior?.within ?? ''}
        aria-label="Within path"
        placeholder="Within path"
      />
    </>
  );
}

function Fields({ mode, previous, selected }: Pick<FormProps, 'mode' | 'previous' | 'selected'>) {
  if (mode === code.search) {
    return <SearchFields previous={previous} />;
  }
  const targets = previous?.mode === code.search ? undefined : previous;
  return (
    <>
      <textarea
        name="targets"
        key={selected.join('\n')}
        rows={1}
        required
        aria-label="Targets"
        defaultValue={(selected.length ? selected : (targets?.targets ?? [])).join('\n')}
        placeholder="Paths or path:line, one per line"
      />
      {mode === code.outline && (
        <input
          name="kind"
          defaultValue={targets?.mode === code.outline ? (targets.kind ?? '') : ''}
          aria-label="Symbol kind"
          placeholder="Symbol kind"
        />
      )}
    </>
  );
}

const bounds = {
  [code.search]: 100,
  [code.outline]: undefined,
  [code.expand]: 3,
  [code.impact]: 10,
};

function operation(query: Query): LoadingLabel {
  switch (query.mode) {
    case code.search:
      return 'Searching code…';
    case code.outline:
      return query.targets[0] === '.' ? progress.packages : 'Loading outline…';
    case code.expand:
      return progress.source;
    case code.impact:
      return 'Loading consumers…';
  }
}

function QueryForm({ mode, go, selected, pending, opening, previous }: FormProps) {
  const search = mode === code.search;
  const size = search ? 'limit' : 'depth';
  return (
    <S.Form
      onSubmit={(e) => {
        e.preventDefault();
        const query = formQuery(mode, new FormData(e.currentTarget));
        if (query.mode === code.search ? query.query : query.targets.length) go(query);
      }}
    >
      <S.Fields>
        <Fields {...{ mode, selected, previous }} />
        <S.Primary type="submit" disabled={!!pending}>
          {mode.slice('code_'.length)}
        </S.Primary>
      </S.Fields>
      <S.Row>
        <Button
          type="button"
          startIcon={<Folder />}
          onClick={() => {
            go({ mode: code.outline, targets: ['.'] });
          }}
        >
          Browse packages
        </Button>
        {pending && <Loading label={operation(pending)} inline />}
        {opening && <Loading label={progress.packages} inline />}
        <S.Options>
          <summary>Options</summary>
          <label>
            {search ? 'Limit' : 'Depth'}{' '}
            <input
              aria-label={size}
              type="number"
              min={search || mode === code.impact ? 1 : 0}
              max={bounds[mode]}
              name={size}
              defaultValue={
                (previous?.mode === code.search ? previous.limit : previous?.depth) ?? ''
              }
              placeholder="Auto"
            />
          </label>
        </S.Options>
      </S.Row>
    </S.Form>
  );
}

function caption(query: Query) {
  if (query.mode === code.outline)
    return `${query.kind === 'function' ? 'Functions' : 'Outline'} / ${title(query) === '.' ? 'Repository' : (title(query) ?? '')}`;
  if (query.mode === code.expand)
    return `Source · depth ${query.depth ?? 0} / ${title(query) ?? ''}`;
  return `${query.mode.slice('code_'.length)} / ${title(query) ?? ''}`;
}

function ContextAction({ page, go }: { page: Page; go: Go }) {
  const { query } = page;
  if (query.mode === code.expand) {
    const depth = (query.depth ?? 0) + 1;
    if (depth > 3) return null;
    return (
      <Button
        title={`Include dependency sources to depth ${depth}`}
        onClick={() => {
          go({ mode: code.expand, targets: query.targets, depth });
        }}
      >
        Depth +1
      </Button>
    );
  }
  if (query.mode !== code.outline || query.kind === 'function') return null;
  return (
    <Button
      onClick={() => {
        go({ mode: code.outline, targets: query.targets, kind: 'function' });
      }}
    >
      All functions
    </Button>
  );
}

type TrailProps = { pages: Page[]; back: (index: number) => void; go: Go };

function Trail({ pages, back, go }: TrailProps) {
  const page = pages.at(-1);
  if (!page) return null;
  const { next } = page.result;
  return (
    <S.Trail>
      <Button
        disabled={pages.length < 2}
        startIcon={<Back />}
        onClick={() => {
          back(pages.length - 2);
        }}
      >
        Back
      </Button>
      <nav
        aria-label="Exploration history"
        ref={(node) => {
          if (node) node.scrollLeft = node.scrollWidth;
        }}
      >
        {pages.map(({ query }, i) => (
          <button
            key={i}
            title={title(query)}
            disabled={i === pages.length - 1}
            onClick={() => {
              back(i);
            }}
          >
            {caption(query)}
            {query.offset ? ` · ${query.offset}` : ''}
          </button>
        ))}
      </nav>
      <ContextAction page={page} go={go} />
      {typeof next === 'number' && next > (page.query.offset ?? 0) && (
        <Button
          onClick={() => {
            go({ ...page.query, offset: next });
          }}
        >
          Next page
        </Button>
      )}
    </S.Trail>
  );
}

function Selection({ targets, go, clear }: { targets: string[]; go: Go; clear: () => void }) {
  if (!targets.length) return null;
  return (
    <S.Batch>
      <strong title={targets.join('\n')}>{targets.length} selected</strong>
      {([code.outline, code.expand, code.impact] as const).map((mode) => (
        <Button
          key={mode}
          onClick={() => {
            go({ mode, targets });
          }}
        >
          {mode.slice('code_'.length)}
        </Button>
      ))}
      <Button
        title="Expand selected sources with direct dependencies"
        onClick={() => {
          go({ mode: code.expand, targets, depth: 1 });
        }}
      >
        Source +1
      </Button>
      <Button onClick={clear}>Clear</Button>
    </S.Batch>
  );
}

function useHistory(mode: Mode) {
  const [pages, setPages] = useState<Page[]>([]);
  const [error, fail] = useState('');
  const [pending, setPending] = useState<Query>();
  const ticket = useRef(0);
  useEffect(() => {
    if (mode !== code.search || pages.length || ticket.current) return;
    let live = true;
    const current = () => live && ticket.current === 0;
    const showRoot = (root: Page) => {
      if (current()) setPages([root]);
    };
    const showError = (err: unknown) => {
      if (current()) fail(String(err));
    };
    const timer = window.setTimeout(() => {
      if (!current()) return;
      fail('');
      void read({ mode: code.outline, targets: ['.'] }).then(showRoot, showError);
    }, 0);
    return () => {
      live = false;
      clearTimeout(timer);
    };
  }, [mode, pages.length]);
  const go: Go = (query) => {
    const id = ++ticket.current;
    setPending(query);
    fail('');
    void read(query, pages.at(-1)).then(
      (page) => {
        if (id !== ticket.current) return;
        setPending(undefined);
        setPages((old) => [...old.slice(-29), page]);
      },
      (reason: unknown) => {
        if (id !== ticket.current) return;
        setPending(undefined);
        fail(String(reason));
      },
    );
  };

  function back(index: number) {
    ++ticket.current;
    setPending(undefined);
    fail('');
    setPages(pages.slice(0, index + 1));
  }

  return { pages, pending, error, go, back };
}

export function Explorer({ mode }: { mode: Mode }) {
  const { pages, pending, error, go, back } = useHistory(mode);
  const [selected, select] = useState<string[]>([]);

  function toggle(target: string) {
    select((current) =>
      current.includes(target) ? current.filter((t) => t !== target) : [...current, target],
    );
  }

  const page = pages.at(-1);
  const opening = mode === code.search && !page && !pending && !error;
  const previous = pages.findLast((p) => p.query.mode === mode)?.query;
  const list = pages.findLast((p) => p.query.mode !== code.expand);
  return (
    <S.Root>
      <QueryForm
        previous={previous}
        key={JSON.stringify(previous ?? mode)}
        {...{ mode, go, selected, pending, opening }}
      />
      <Selection
        targets={selected}
        go={go}
        clear={() => {
          select([]);
        }}
      />
      <Trail {...{ pages, back, go }} />
      {error && <Alert severity="error">{error}</Alert>}
      {page && (page.result.files.length > 0 || (!pending && !error)) && (
        <Results {...{ page, list, selected, toggle, go }} />
      )}
    </S.Root>
  );
}
