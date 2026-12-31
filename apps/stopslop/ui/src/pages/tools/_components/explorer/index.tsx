import Alert from '@mui/material/Alert';
import Button from '@mui/material/Button';
import TextField from '@mui/material/TextField';
import { useContext, useEffect, useEffectEvent, useRef, useState } from 'react';

import { Loading, type LoadingLabel, progress } from '@/_components/loading';
import { PathInput } from '@/_components/path';
import { targetText, toolIssue, toolPaths } from '@/_components/path/model';
import { code, type Go, type Mode, type Page, type Query } from '@/api/code';
import { toolLabel } from '@/api/tools';

import { Checkout, readPage } from './checkout';
import { Location } from './location';
import { formQuery, Options, queryIssue, SymbolKind } from './options';
import { Results, targetLimit } from './results';
import * as S from './styles';

export { isCode, toolOrder } from '@/api/code';

type FormProps = {
  previous?: Query;
  mode: Mode;
  go: Go;
  selected: string[];
  pending?: Query;
  opening?: Query;
};

function Paths({ mode, initial }: { mode: Mode; initial: string }) {
  // Result checkboxes supply defaults until the user edits the field independently.
  const [draft, edit] = useState<string>();
  const value = draft ?? initial;
  const targets = mode !== code.search;
  const kind = mode === code.expand || mode === code.impact ? 'file' : 'either';
  const paths = toolPaths(value, targets);
  const assignment = useContext(Checkout);
  if (assignment)
    return (
      <TextField
        name={targets ? 'targets' : 'within'}
        size="small"
        label={targets ? 'Targets in checkout' : 'Limit to'}
        required={targets}
        multiline={targets}
        placeholder={targets ? 'One path or symbol per line' : 'Entire checkout'}
        value={value}
        onChange={(event) => {
          edit(event.target.value);
        }}
      />
    );
  return (
    <PathInput
      name={targets ? 'targets' : 'within'}
      label={targets ? (kind === 'file' ? 'Files or symbols' : 'Files or directories') : 'Limit to'}
      placeholder={targets ? 'One path, path:line or path:symbol per line' : 'Entire repository'}
      multiple={targets}
      symbols={targets}
      required={targets}
      issue={toolIssue(paths, kind, targets)}
      {...{ kind, value }}
      onChange={(text) => {
        edit(text === initial ? undefined : text);
      }}
    />
  );
}

function SearchFields({ previous }: Pick<FormProps, 'previous'>) {
  const prior = previous?.mode === code.search ? previous : undefined;
  return (
    <>
      <TextField
        type="search"
        required
        name="query"
        defaultValue={prior?.query}
        label={toolLabel(code.search)}
        placeholder="Name, path or question"
        slotProps={{ inputLabel: { shrink: true } }}
      />
      <Paths mode={code.search} initial={prior?.within ?? ''} />
    </>
  );
}

function Fields({ mode, previous, selected }: Pick<FormProps, 'mode' | 'previous' | 'selected'>) {
  if (mode === code.search) return <SearchFields previous={previous} />;
  const targets = previous?.mode === code.search ? undefined : previous;
  return (
    <>
      <Paths
        mode={mode}
        initial={(selected.length ? selected : (targets?.targets ?? [])).map(targetText).join('\n')}
      />
      {mode === code.outline && <SymbolKind previous={previous} />}
    </>
  );
}

function operation(query: Query): LoadingLabel {
  switch (query.mode) {
    case code.search:
      return 'Searching code…';
    case code.outline:
      return query.targets[0] === '.' ? progress.files : 'Loading outline…';
    case code.expand:
      return progress.source;
    case code.impact:
      return 'Loading consumers…';
  }
}

const instructions = {
  [code.search]: 'Find files and symbols, or browse the repository below.',
  [code.outline]: 'Browse folders and see declarations without opening the source.',
  [code.expand]: 'Read the selected code alongside the signatures it uses.',
  [code.impact]: 'Find callers and tests that a change could affect.',
};

const actions = {
  [code.search]: 'Search',
  [code.outline]: 'Show outline',
  [code.expand]: toolLabel(code.expand),
  [code.impact]: toolLabel(code.impact),
};

function QueryForm({ mode, go, selected, pending, opening, previous }: FormProps) {
  const [issue, report] = useState('');
  const loading = pending ?? opening;
  return (
    <S.Form
      onChange={() => {
        report('');
      }}
      onSubmit={(e) => {
        e.preventDefault();
        const query = formQuery(mode, new FormData(e.currentTarget));
        const problem = queryIssue(query);
        report(problem);
        if (!problem) go(query);
      }}
    >
      <S.Fields>
        <Fields {...{ mode, selected, previous }} />
        <Button variant="contained" type="submit" disabled={!!pending && !opening}>
          {actions[mode]}
        </Button>
      </S.Fields>
      <S.Row>
        {loading ? (
          <Loading label={operation(loading)} inline />
        ) : (
          <span>{instructions[mode]}</span>
        )}
        <Options {...{ mode, previous }} />
      </S.Row>
      {issue && <Alert severity="warning">{issue}</Alert>}
    </S.Form>
  );
}

function Selection({ targets, go, clear }: { targets: string[]; go: Go; clear: () => void }) {
  if (!targets.length) return null;
  return (
    <S.Batch>
      <strong role="status" title={targets.join('\n')}>
        {targets.length} of {targetLimit} selected
        {targets.length === targetLimit &&
          '. Deselect a target or clear the selection to add another.'}
      </strong>
      {([code.outline, code.expand, code.impact] as const).map((mode) => (
        <Button
          key={mode}
          onClick={() => {
            go({ mode, targets });
          }}
        >
          {actions[mode]}
        </Button>
      ))}
      <Button onClick={clear}>Clear</Button>
    </S.Batch>
  );
}

function sameQuery(a: Query, b: Query) {
  return JSON.stringify(a) === JSON.stringify(b);
}

type Bookmark = Pick<Page, 'query' | 'starts'> & {
  mode: Mode;
  list?: Query;
  form?: Query;
  selected: string[];
};

function entry() {
  const state = window.history.state as { key?: string; explorer?: Bookmark } | null;
  return { state, url: window.location.href };
}

async function restoreList(assignment?: string, query?: Query) {
  if (!query) return;
  try {
    return await readPage(assignment, query);
  } catch (reason) {
    return `Could not restore the results list: ${String(reason)}`;
  }
}

type Visit = { page: Page; list?: Page; form?: Query };

function useHistory(mode: Mode, saved?: Bookmark) {
  const assignment = useContext(Checkout);
  const [pages, setPages] = useState<Visit[]>([]);
  const [error, fail] = useState('');
  const [pending, setPending] = useState<Query>();
  const ticket = useRef(0);
  const [first] = useState<Query | undefined>(() => {
    if (saved) return saved.query;
    if (mode === code.search || mode === code.outline)
      return { mode: code.outline, targets: ['.'] };
  });

  // Keep the list and form query even when their original visit falls out of Back history.
  function visit(page: Page, last?: Visit): Visit {
    return {
      page,
      list: page.query.mode === code.expand ? last?.list : page,
      form: page.query.mode === mode ? page.query : (last?.form ?? saved?.form),
    };
  }

  const go: Go = (query) => {
    if (pending && sameQuery(query, pending)) return;
    const id = ++ticket.current;
    setPending(query);
    fail('');
    const restore = !pages.length && query === first ? saved : undefined;
    const previous = restore?.starts
      ? { query, starts: restore.starts, result: { files: [] } }
      : pages.at(-1)?.page;
    void Promise.all([
      readPage(assignment, query, previous),
      restoreList(assignment, restore?.list),
    ]).then(
      ([page, list]) => {
        if (id !== ticket.current) return;
        setPending(undefined);
        setPages((old) => {
          if (typeof list === 'string') {
            const notice = [page.result.notice, list].filter(Boolean).join(' ');
            return [visit({ ...page, result: { ...page.result, notice } })];
          }
          const visits = list ? [visit(list)] : old;
          const last = visits.at(-1);
          const next = visit(page, last);
          if (last && sameQuery(query, last.page.query)) return visits.with(-1, next);
          return [...visits, next].slice(-30);
        });
      },
      (reason: unknown) => {
        if (id !== ticket.current) return;
        setPending(undefined);
        fail(String(reason));
      },
    );
  };

  const open = useEffectEvent(() => {
    if (first && !ticket.current) go(first);
  });
  useEffect(() => {
    const timer = window.setTimeout(open, 0);
    return () => {
      window.clearTimeout(timer);
    };
  }, []);

  function back() {
    ++ticket.current;
    setPending(undefined);
    fail('');
    setPages(pages.slice(0, -1));
  }

  const opening = !pages.length && !error && (!pending || pending === first) ? first : undefined;
  const retry = !pages.length && !pending && error ? first : undefined;
  return { pages, pending, error, go, back, opening, retry };
}

function useExplorer(mode: Mode) {
  const [initial] = useState(entry);
  const bookmark = initial.state?.explorer;
  const saved = bookmark?.mode === mode ? bookmark : undefined;
  const history = useHistory(mode, saved);
  const { page, list, form: previous } = history.pages.at(-1) ?? {};
  const form = previous === page?.query || previous === list?.query ? undefined : previous;
  const [selected, select] = useState<string[]>(saved?.selected ?? []);

  function toggle(target: string) {
    select((current) => {
      if (current.includes(target)) return current.filter((t) => t !== target);
      return current.length < targetLimit ? [...current, target] : current;
    });
  }

  useEffect(() => {
    const { state, url } = entry();
    if (!page || url !== initial.url || state?.key !== initial.state?.key) return;
    // Keep the router's entry intact and refetch both panes on return, never store source.
    const { query, starts } = page;
    // A failed list read can recover on the next visit to this entry.
    const restoredList = query === saved?.query ? saved.list : undefined;
    const explorer: Bookmark = {
      mode,
      query,
      starts,
      list: list !== page ? (list?.query ?? restoredList) : undefined,
      form,
      selected,
    };
    try {
      window.history.replaceState({ ...state, explorer }, '');
    } catch (error) {
      // Browsers can throttle history writes during rapid selection.
      console.warn('Could not save explorer position', error);
    }
  }, [form, initial, list, mode, page, saved, selected]);

  return { history, page, list, selected, select, toggle, saved };
}

export function Explorer({ mode, assignment }: { mode: Mode; assignment?: string }) {
  return (
    <Checkout.Provider value={assignment}>
      <Browser mode={mode} />
    </Checkout.Provider>
  );
}

function Browser({ mode }: { mode: Mode }) {
  const { history, page, list, selected, select, toggle, saved } = useExplorer(mode);
  const { pages, pending, error, go, back, opening, retry } = history;
  const previous = pages.at(-1)?.form;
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
      {page && <Location page={page} back={pages.length > 1 ? back : undefined} go={go} />}
      {retry && (
        <Button
          onClick={() => {
            go(retry);
          }}
        >
          {saved ? 'Retry loading results' : 'Retry opening repository'}
        </Button>
      )}
      {error && <Alert severity="error">{error}</Alert>}
      {page && (page.result.files.length > 0 || (!pending && !error)) && (
        <Results {...{ page, list, selected, toggle, go }} />
      )}
    </S.Root>
  );
}
