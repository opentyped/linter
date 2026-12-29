import Refresh from '@mui/icons-material/Refresh';
import Alert from '@mui/material/Alert';
import IconButton from '@mui/material/IconButton';
import { useContext, useEffect, useReducer, useState } from 'react';
import { useLocation } from 'react-router';

import { DraftNotice, LibraryFrame, type LibraryStatus, NewItem } from '@/_components/library';
import { Loading, type LoadingLabel } from '@/_components/loading';
import { Status } from '@/_components/status';
import {
  ApiError,
  deleteAnnotation,
  listAnnotations,
  listUnavailable,
  unavailableTargets,
} from '@/api/http';
import { annotationsLink, docsAddress } from '@/api/routes';
import { draftGuard, useReplace, useRoute } from '@/route';
import { loadError, ProjectVersion, useResource } from '@/store/app';

import { usePreview } from './_components/context';
import { Editor, RunLink, View } from './_components/editor';
import { List, useFilter } from './_components/list';
import {
  type Annotation,
  dirty,
  type Draft,
  edit,
  locationOf,
  type Mode,
  save,
  type Session,
  start,
} from './model';
import * as S from './styles';

type Entry = { run?: number; id?: number | 'new' };

function address(detail: string): Entry | undefined {
  const match = /^(?:(?:runs\/|run:)([1-9]\d*)(?:\/|$))?(new|[1-9]\d*)?$/.exec(detail);
  if (!match) return;
  const run = match[1] ? Number(match[1]) : undefined;
  const id = match[2] === 'new' ? 'new' : match[2] ? Number(match[2]) : undefined;
  if (run && !Number.isSafeInteger(run)) return;
  if (typeof id === 'number' && !Number.isSafeInteger(id)) return;
  return { run, id };
}

export default function Annotations({ mode = 'workspace' }: { mode?: Mode }) {
  const { section, detail } = useRoute();
  const entry = address(mode === 'workspace' ? docsAddress(section, detail).key : '');
  if (!entry)
    return (
      <Alert severity="warning">
        Invalid annotation link. <a href={annotationsLink()}>All annotations</a>
      </Alert>
    );
  return <Workspace mode={mode} entry={entry} />;
}

function pathFor(id?: Entry['id'], run?: number) {
  const path = annotationsLink(run).slice(1);
  return id ? `${path}/${id}` : path;
}

function useLibrary(mode: Mode, { run, id }: Entry, session?: Session) {
  const replace = useReplace();
  const [toolId, selectTool] = useState<number>();
  const [attempt, refresh] = useReducer((n: number) => n + 1, 0);
  const version = useContext(ProjectVersion) + attempt;
  const requested = typeof id === 'number' ? id : toolId;
  const list = useItems(version, { run, id: requested }, session);
  const { items, selected, filters } = list;

  // A refresh or a filter change can move the selection to another note.
  useEffect(() => {
    if (mode !== 'workspace' || session || !items || (!id && !filters.stale) || selected === id)
      return;
    replace(pathFor(selected, run));
  }, [mode, session, items, filters.stale, selected, id, run, replace]);

  function select(next?: Entry['id'], scope?: number) {
    if (mode === 'workspace') replace(pathFor(next, scope));
    else selectTool(typeof next === 'number' ? next : undefined);
  }

  return { list, select, version, refresh };
}

function useSelection(mode: Mode, entry: Entry) {
  const { run, id } = entry;
  const { search } = useLocation();
  const [session, setSession] = useState<Session | undefined>(() =>
    id === 'new' || mode === 'save' ? start(run, new URLSearchParams(search)) : undefined,
  );
  const [message, report] = useState('');
  const [operation, setOperation] = useState<LoadingLabel>();
  const modified = !!session && dirty(session);
  const { list, select, version, refresh } = useLibrary(mode, entry, session);

  function change(next?: Session) {
    setSession(next);
    report('');
  }

  function show(next?: Entry['id'], scope?: number) {
    change(next === 'new' ? start(scope) : undefined);
    select(next, scope);
  }

  function open(next?: Entry['id']) {
    if (operation || !draftGuard.canLeave(modified)) return;
    show(next, run);
  }

  async function write(
    label: LoadingLabel,
    action: () => Promise<Annotation | undefined>,
    revision?: string,
  ) {
    if (operation) return;
    setOperation(label);
    report('');
    try {
      const result = await action();
      if (list.filters.stale) show(list.filters.next(list.selected), run);
      else {
        if (result) list.showSaved();
        show(result?.id, result && result.workflow_id !== run ? undefined : run);
      }
    } catch (error) {
      if (session && error instanceof ApiError && error.reason === 'stale_source')
        setSession({ ...session, linkedRevision: revision });
      report(loadError(error));
    } finally {
      setOperation(undefined);
      refresh();
    }
  }

  function remove(item: Annotation) {
    if (!window.confirm(`Delete annotation #${item.id} at ${locationOf(item)}?`)) return;
    void write('Deleting annotation…', async () => {
      await deleteAnnotation(item);
      return undefined;
    });
  }

  function submit(revision: string) {
    if (session) void write('Saving annotation…', () => save(session, revision), revision);
  }

  return {
    list,
    session,
    change,
    modified,
    message,
    operation,
    version,
    refresh,
    open,
    remove,
    submit,
  };
}

type SelectionKey = { run?: number; id?: number };

function useLists(version: number, { run, id }: SelectionKey, choice?: LibraryStatus) {
  const { data, error } = useResource(listAnnotations, version);
  const inRun = (item: Annotation) => !run || item.workflow_id === run;
  const active = data?.annotations.filter(inRun);
  // Only open recovery for a requested note, an otherwise empty run, or an explicit choice.
  const missing = active && id && !active.some((row) => row.id === id);
  const emptyRun = run && active?.length === 0 && !choice;
  const recover = choice === unavailableTargets || Boolean(missing) || Boolean(emptyRun);
  const lists = useRecovery(version, recover, active);
  return { ...lists, hidden: lists.hidden?.filter(inRun), error: error ?? lists.error };
}

function useRecovery(version: number, requested: boolean, active?: Annotation[]) {
  // A file can disappear between reads. Keep the correction until the active list refreshes.
  const [overlapVersion, setOverlapVersion] = useState<number>();
  const enabled = requested || overlapVersion === version;
  const { data, error } = useResource(listUnavailable, version, enabled);
  const hidden = data?.annotations;
  if (!active || !hidden?.length) return { active, hidden, pending: enabled && !hidden, error };

  const hiddenIds = new Set(hidden.map((row) => row.id));
  const available = active.filter((row) => !hiddenIds.has(row.id));
  if (available.length !== active.length && overlapVersion !== version) setOverlapVersion(version);
  return { active: available, hidden, pending: false, error };
}

function annotationView({ active, hidden, pending }: ReturnType<typeof useLists>, id?: number) {
  // Unavailable targets are stale on the server, but never belong in the review queue.
  const unavailable = hidden?.map((row) => ({ ...row, unavailable: true, stale: false }));
  const rows: Annotation[] | undefined = active?.concat(unavailable ?? []);
  const linked = rows?.find((row) => row.id === id);
  const recovery = linked?.unavailable ?? (!active?.length && hidden?.length);
  const items = pending ? undefined : rows;
  return { rows, items, linked, status: recovery ? unavailableTargets : 'all' } as const;
}

function useItems(version: number, { run, id }: SelectionKey, session?: Session) {
  const [choice, setChoice] = useState<{ status?: LibraryStatus }>({});
  // Direct links and drafts need their exact note. A filtered list can advance instead.
  const requested = session ? session.base?.id : choice.status ? undefined : id;
  const lists = useLists(version, { run, id: requested }, choice.status);
  const { rows, items, linked, status } = annotationView(lists, id);
  const filters = useFilter(rows, run, choice.status ?? status, (status) => {
    setChoice({ status });
  });
  const selected = session ? requested : filters.current(requested, linked);
  const item = items?.find((item) => item.id === selected);
  const outside = !!item && !filters.matches.includes(item);
  const missing = items && selected && !item ? 'Annotation not found in this view.' : undefined;
  return {
    items,
    selected,
    item,
    error: lists.error ?? missing,
    showSaved() {
      // A later click wins even if the user returned to the original filter.
      setChoice((current) => (current === choice ? { status: 'all' } : current));
    },
    filters,
    outside,
  };
}

function Workspace({ mode, entry }: { mode: Mode; entry: Entry }) {
  const state = useSelection(mode, entry);
  const { operation, open, modified, refresh } = state;
  const { run } = entry;
  const { items, selected, error, filters } = state.list;
  return (
    <LibraryFrame>
      <draftGuard.UnsavedChanges dirty={modified} saving={!!operation} />
      <List data={items} {...{ selected, open, filters }}>
        <S.Actions>
          {mode === 'workspace' || mode === 'save' ? (
            <NewItem
              disabled={!!operation}
              onClick={() => {
                open('new');
              }}
            >
              + New annotation
            </NewItem>
          ) : (
            <strong>Annotations</strong>
          )}
          <IconButton
            aria-label="Refresh annotations"
            title="Refresh annotations"
            size="small"
            onClick={refresh}
            disabled={!!operation}
          >
            <Refresh fontSize="small" />
          </IconButton>
        </S.Actions>
        {run && (
          <S.Bar>
            <RunLink id={run} />
            <a className="docs-btn" href={annotationsLink()}>
              All annotations
            </a>
          </S.Bar>
        )}
      </List>
      {operation && (
        <S.Progress>
          <Loading label={operation} inline />
        </S.Progress>
      )}
      <S.Panel className="docs-work" inert={!!operation}>
        {state.message && <Alert severity="error">{state.message}</Alert>}
        {(!items || error) && (
          <div>
            <Status error={error} retry={refresh} label="Loading annotations…" />
          </div>
        )}
        <Detail mode={mode} state={state} />
      </S.Panel>
    </LibraryFrame>
  );
}

type DetailProps = { mode: Mode; state: ReturnType<typeof useSelection> };

function Detail({ mode, state }: DetailProps) {
  const { items, item, outside, error, filters } = state.list;
  if (state.session) return <Selection {...{ mode, state }} draft={state.session.draft} />;
  if (!items || error) return null;
  if (outside) return <p>Select a matching annotation or clear the filter.</p>;
  if (item) return <Selection {...{ mode, state }} draft={item} />;
  if (filters.intent.active && !filters.intent.results) return null;
  if (filters.stale)
    return (
      <p role="status">
        {filters.search.trim()
          ? 'No matching annotations need review.'
          : 'No annotations need review.'}
      </p>
    );
  return <p>Select an annotation to view its target.</p>;
}

// Keep the same verification request when a reader opens the editor.
function Selection({ mode, state, draft }: DetailProps & { draft: Draft }) {
  const { item, items, outside } = state.list;
  const { session, version } = state;
  const awaitingItem = !!session?.base && !item;
  const source = usePreview(draft, version, item ?? session?.base, awaitingItem);
  if (session)
    return (
      <>
        {outside && <DraftNotice />}
        <Editor {...state} session={session} source={source} incoming={item} groups={items ?? []} />
      </>
    );
  return (
    item && (
      <View
        {...state}
        item={item}
        mode={mode}
        source={source}
        onEdit={(item) => {
          state.change(edit(item));
        }}
      />
    )
  );
}
