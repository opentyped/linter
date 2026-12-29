import Alert from '@mui/material/Alert';
import Button from '@mui/material/Button';
import TextField from '@mui/material/TextField';
import { useEffect, useRef, useState } from 'react';

import { Loading, type LoadingLabel, progress } from '@/_components/loading';
import { PathInput } from '@/_components/path';
import { targetText, toolIssue, toolPaths } from '@/_components/path/model';
import { code, type Go, type Mode, type Page, type Query, read } from '@/api/code';
import { toolLabel } from '@/api/tools';

import { Location } from './location';
import { Options, queryIssue, SymbolKind } from './options';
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
  const targets = toolPaths(text('targets'), true);
  const depth = number(data, 'depth');
  if (mode === code.outline) return { mode, targets, depth, kind: text('kind') || undefined };
  if (mode === code.expand) {
    const context = number(data, 'context');
    if (context !== undefined) return { mode, targets, context };
  }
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

function Paths({ mode, initial }: { mode: Mode; initial: string }) {
  // Result checkboxes supply defaults until the user edits the field independently.
  const [draft, edit] = useState<string>();
  const value = draft ?? initial;
  const targets = mode !== code.search;
  const kind = mode === code.expand || mode === code.impact ? 'file' : 'either';
  const paths = toolPaths(value, targets);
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
        <S.Primary type="submit" disabled={!!pending}>
          {actions[mode]}
        </S.Primary>
      </S.Fields>
      <S.Row>
        {pending || opening ? (
          <Loading label={pending ? operation(pending) : progress.files} inline />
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
      <strong title={targets.join('\n')}>{targets.length} selected</strong>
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

function useHistory(mode: Mode) {
  const [pages, setPages] = useState<Page[]>([]);
  const [error, fail] = useState('');
  const [pending, setPending] = useState<Query>();
  const ticket = useRef(0);
  const browse = mode === code.search || mode === code.outline;
  useEffect(() => {
    if (!browse || pages.length || ticket.current) return;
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
  }, [browse, pages.length]);
  const go: Go = (query) => {
    if (pending && sameQuery(query, pending)) return;
    const id = ++ticket.current;
    setPending(query);
    fail('');
    void read(query, pages.at(-1)).then(
      (page) => {
        if (id !== ticket.current) return;
        setPending(undefined);
        setPages((old) => {
          const last = old.at(-1);
          const replace = last && sameQuery(query, last.query);
          return [...old.slice(-29, replace ? -1 : undefined), page];
        });
      },
      (reason: unknown) => {
        if (id !== ticket.current) return;
        setPending(undefined);
        fail(String(reason));
      },
    );
  };

  function back() {
    ++ticket.current;
    setPending(undefined);
    fail('');
    setPages(pages.slice(0, -1));
  }

  const opening = browse && !pages.length && !pending && !error;
  const retry = browse && !pages.length && !pending && !!error;
  return { pages, pending, error, go, back, opening, retry };
}

export function Explorer({ mode }: { mode: Mode }) {
  const { pages, pending, error, go, back, opening, retry } = useHistory(mode);
  const [selected, select] = useState<string[]>([]);

  function toggle(target: string) {
    select((current) =>
      current.includes(target) ? current.filter((t) => t !== target) : [...current, target],
    );
  }

  const page = pages.at(-1);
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
      {page && <Location page={page} back={pages.length > 1 ? back : undefined} go={go} />}
      {retry && (
        <Button
          onClick={() => {
            go({ mode: code.outline, targets: ['.'] });
          }}
        >
          Retry opening repository
        </Button>
      )}
      {error && <Alert severity="error">{error}</Alert>}
      {page && (page.result.files.length > 0 || (!pending && !error)) && (
        <Results {...{ page, list, selected, toggle, go }} />
      )}
    </S.Root>
  );
}
