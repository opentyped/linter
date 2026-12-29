import { Alert, Button, Snackbar } from '@mui/material';
import {
  type ComponentType,
  type Ref,
  useEffect,
  useImperativeHandle,
  useRef,
  useState,
} from 'react';

import { ApiError } from '@/api/http';

import { Loading, type LoadingLabel, progress, runLabels } from '../loading';
import { Editor } from './editor';
import { useHistory, useRead } from './history';
import { Library, type View } from './library';
import {
  type Catalog,
  type Document,
  executeRun,
  readCatalog,
  records,
  type RunCommand,
  writeDefinition,
} from './model';
import { Drafts, useProgress } from './recovery';
import { ReviseRequirements } from './revise';
import { Status } from './runs';
import * as S from './styles';

export const chooseWorkflow = 'Choose a workflow';

type Props = {
  guard?: {
    canLeave: (dirty: boolean) => boolean;
    UnsavedChanges: ComponentType<{ dirty: boolean; saving: boolean }>;
  };
  onSelection?: (selection: Selection) => void;
  entry?: Selection;
  views: [View, ...View[]];
  switchView?: Ref<(view: View) => void>;
  onProjectChange?: () => void;
};
type WorkspaceProps = Props & { initial: Catalog };
type Selection = { view: View; id?: string | number; group?: string };

export function Studio(props: Props) {
  const [attempt, retry] = useState(0);
  const { data: catalog, error } = useRead(readCatalog, attempt);
  if (!catalog)
    return error ? (
      <Alert
        severity="error"
        action={
          <Button
            onClick={() => {
              retry(attempt + 1);
            }}
          >
            Retry
          </Button>
        }
      >
        {error}
      </Alert>
    ) : (
      <Loading label={progress.catalog} />
    );
  return <Workspace {...props} initial={catalog} />;
}

function first(catalog: Catalog, view: View): Selection {
  return { view, id: view === 'run' ? undefined : records(catalog, view)[0]?.id };
}

function useWorkspace({ views, initial, entry, onProjectChange, guard }: WorkspaceProps) {
  const [catalog, set] = useState(initial);
  const viewAtStart = entry?.view ?? views[0];
  const [selection, select] = useState(() => (entry?.id ? entry : first(initial, viewAtStart)));
  const [revision, bump] = useState(0);
  const [edited, edit] = useState(false);
  const [brief, revise] = useState<string>();
  const { execute, ...request } = useRequest();
  const progress = useProgress();
  const { view, id } = selection;
  const history = useHistory(view === 'run', typeof id === 'number' ? id : undefined);
  const item = view === 'run' ? undefined : records(catalog, view).find((d) => d.id === id);

  function navigate(next: Selection) {
    if (guard && !guard.canLeave(edited || !!brief)) return;
    edit(false);
    revise(undefined);
    request.fail('');
    if (view === 'run' && next.id !== history.id) history.clearDetail();
    select(next);
    bump((n) => n + 1);
  }

  function write(value: Document, remove = false) {
    if (view === 'run') return;
    void execute(`${remove ? 'Deleting' : 'Saving'} ${view}…`, async () => {
      const change = remove ? { remove: value.id } : { save: value };
      const { saved, data } = await writeDefinition(catalog, view, change);
      set(data);
      if (view === 'workflow' && remove) progress.drafts.setRequest(value.id);
      if (view === 'workflow') onProjectChange?.();
      bump((n) => n + 1);
      edit(false);
      select(saved ? { view, id: saved.id } : first(data, view));
      request.notify(remove ? 'Deleted ' + value.id : 'Saved ' + value.id);
    });
  }

  function run(command: RunCommand) {
    void execute(runLabels[command.action], async () => {
      const result = await executeRun(command).catch((error: unknown) => {
        if (command.action !== 'mark' || !progress.recover(error, command.body)) throw error;
        select({ view: 'run', id: command.body.run });
        history.refresh();
      });
      if (!result) return;
      if (command.action === 'start') {
        if (command.body.previous_run === undefined) progress.drafts.setRequest(command.body.name);
        else revise(undefined);
      }
      if (command.action === 'mark') progress.drafts.submitted(command.body);
      history.accept(result);
      select({ view: 'run', id: result.id });
      if (command.action !== 'mark') onProjectChange?.();
      if (command.action === 'apply')
        request.notify('Specification applied. Verify the lock and coverage before marking done.');
    });
  }

  return {
    revision,
    dirty: edited || !!brief || progress.unsaved,
    brief,
    revise,
    catalog,
    ...selection,
    item,
    navigate,
    write,
    run,
    history,
    refresh: () => {
      select({ view: 'run', id: history.id ?? id });
      history.refresh();
    },
    ...request,
    edit,
    progress,
  };
}

function Workspace(props: WorkspaceProps) {
  const state = useWorkspace(props);
  const { view, id } = state;
  const { operation, error, fail, message, notify, brief, revise } = state;
  const { onSelection, guard } = props;
  const selected = view === 'run' ? state.history.id : id;
  // A local view change keeps run notes and start requests in this workspace.
  useImperativeHandle(props.switchView, () => (next: View) => {
    if (!operation && next !== view && props.views.includes(next))
      state.navigate(first(state.catalog, next));
  });
  useEffect(() => {
    onSelection?.({ view, id: selected });
  }, [onSelection, view, selected]);
  return (
    <S.Root>
      {guard && <guard.UnsavedChanges dirty={state.dirty} saving={state.dirty && !!operation} />}
      {operation && brief === undefined && (
        <S.Activity>
          <Loading label={operation} inline />
        </S.Activity>
      )}
      <Side {...state} />
      <S.Main inert={!!operation} aria-busy={!!operation}>
        {error && brief === undefined && (
          <Alert
            severity="error"
            onClose={() => {
              fail('');
            }}
          >
            {String(error)}
          </Alert>
        )}
        {view === 'run' && state.progress.notice}
        <Drafts.Provider value={state.progress.drafts}>
          <Panel {...state} />
        </Drafts.Provider>
      </S.Main>
      {brief !== undefined && state.history.data && (
        <ReviseRequirements
          run={state.history.data}
          request={brief}
          saving={!!operation}
          error={error}
          edit={revise}
          cancel={(stale) => {
            if (guard && !guard.canLeave(!!brief)) return;
            fail('');
            revise(undefined);
            if (stale) state.refresh();
          }}
          start={(body) => {
            state.run({ action: 'start', body });
          }}
        />
      )}
      <Snackbar
        open={!!message}
        message={message}
        autoHideDuration={2400}
        onClose={() => {
          notify('');
        }}
      />
    </S.Root>
  );
}

function Panel(state: ReturnType<typeof useWorkspace>) {
  const { revision, catalog, view, id, group = '', item, write, run, edit } = state;
  if (view === 'run') return <RunPanel {...state} />;
  if (id && !item)
    return (
      <Alert severity="warning">
        The {view} {id} is unavailable. Choose another {view}.
      </Alert>
    );
  return (
    <Editor
      key={revision}
      kind={view}
      original={item}
      {...{ group, catalog }}
      dirty={edit}
      save={write}
      remove={() => {
        if (item) write(item, true);
      }}
      start={(request, mode) => {
        if (typeof id === 'string') run({ action: 'start', body: { name: id, request, mode } });
      }}
    />
  );
}

function RunPanel({
  history,
  refresh,
  navigate,
  catalog,
  run,
  revise,
  fail,
}: ReturnType<typeof useWorkspace>) {
  const choose = () => {
    navigate(first(catalog, 'workflow'));
  };
  if (history.missing) {
    const { latest } = history.missing;
    const open = () => {
      navigate({ view: 'run', id: latest });
    };
    return (
      <Alert
        severity="warning"
        action={
          latest ? (
            <Button onClick={open}>View run #{latest}</Button>
          ) : (
            <Button onClick={choose}>{chooseWorkflow}</Button>
          )
        }
      >
        {history.error}
      </Alert>
    );
  }
  if (history.error)
    return (
      <Alert severity="error" action={<Button onClick={refresh}>Retry</Button>}>
        {history.error}
      </Alert>
    );
  if (history.loading)
    return <Loading label={history.id === undefined ? progress.runs : progress.run} />;
  const detail = history.data;
  if (!detail) return <Button onClick={choose}>{chooseWorkflow}</Button>;
  return (
    <Status
      key={detail.id}
      run={detail}
      revise={() => {
        fail('');
        revise('');
      }}
      apply={() => {
        run({ action: 'apply', body: { run: detail.id } });
      }}
      mark={(body) => {
        run({ action: 'mark', body });
      }}
    />
  );
}

function Side({
  operation,
  view,
  catalog,
  id,
  navigate,
  history,
  refresh,
}: ReturnType<typeof useWorkspace>) {
  return (
    <S.Side inert={!!operation}>
      {(view !== 'run' || history.runs.length > 0 || (!history.loading && !history.error)) && (
        <Library
          key={view}
          {...{ catalog, view, runs: history.runs, selected: view === 'run' ? history.id : id }}
          pick={(id, group) => {
            navigate({ view, id, group });
          }}
        />
      )}
      {view === 'run' && <Button onClick={refresh}>Refresh runs</Button>}
    </S.Side>
  );
}

function useRequest() {
  const pending = useRef(false);
  const [operation, setOperation] = useState<LoadingLabel>();
  const [error, fail] = useState<string | ApiError>('');
  const [message, notify] = useState('');

  async function execute(label: LoadingLabel, work: () => Promise<void>) {
    if (pending.current) return;
    pending.current = true;
    setOperation(label);
    fail('');
    try {
      await work();
    } catch (reason) {
      fail(
        reason instanceof ApiError
          ? reason
          : String(reason).trim() || 'Unable to complete the request.',
      );
    } finally {
      pending.current = false;
      setOperation(undefined);
    }
  }

  return { operation, error, fail, execute, message, notify };
}
