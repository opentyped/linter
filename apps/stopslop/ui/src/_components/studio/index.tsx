import { Alert, Button, Snackbar, Tab, Tabs } from '@mui/material';
import { type ComponentType, useEffect, useState } from 'react';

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
  const [selection, select] = useState(() => entry ?? first(initial, views[0]));
  const [revision, bump] = useState(0);
  const [dirty, edit] = useState(false);
  const { operation, error, fail, execute } = useRequest();
  const [message, notify] = useState('');
  const progress = useProgress();
  const { view, id } = selection;
  const history = useHistory(view === 'run', typeof id === 'number' ? id : undefined);
  const item = view === 'run' ? undefined : records(catalog, view).find((d) => d.id === id);

  function navigate(next: Selection) {
    if (guard && !guard.canLeave(dirty)) return;
    edit(false);
    fail('');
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
      notify(remove ? 'Deleted ' + value.id : 'Saved ' + value.id);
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
      if (command.action === 'start') progress.drafts.setRequest(command.body.name);
      if (command.action === 'mark') progress.drafts.submitted(command.body);
      history.accept(result);
      select({ view: 'run', id: result.id });
      if (command.action !== 'mark') onProjectChange?.();
      if (command.action === 'apply') {
        notify('Specification applied. Verify the lock and coverage before marking done.');
      }
    });
  }

  return {
    revision,
    dirty: dirty || progress.unsaved,
    views,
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
    operation,
    error,
    fail,
    edit,
    message,
    progress,
    notify,
  };
}

function Workspace(props: WorkspaceProps) {
  const state = useWorkspace(props);
  const { view, id } = state;
  const { operation, error, fail, message, notify } = state;
  const { onSelection, guard } = props;
  const selected = view === 'run' ? state.history.id : id;
  useEffect(() => {
    onSelection?.({ view, id: selected });
  }, [onSelection, view, selected]);
  return (
    <S.Root>
      {guard && <guard.UnsavedChanges dirty={state.dirty} saving={state.dirty && !!operation} />}
      {operation && (
        <S.Activity>
          <Loading label={operation} inline />
        </S.Activity>
      )}
      <Side {...state} />
      <S.Main inert={!!operation} aria-busy={!!operation}>
        {error && (
          <Alert
            severity="error"
            onClose={() => {
              fail('');
            }}
          >
            {error}
          </Alert>
        )}
        {view === 'run' && state.progress.notice}
        <Drafts.Provider value={state.progress.drafts}>
          <Panel {...state} />
        </Drafts.Provider>
      </S.Main>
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
    return <Alert severity="warning">Workflow {id} is unavailable. Choose another workflow.</Alert>;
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

function RunPanel({ history, refresh, navigate, catalog, run }: ReturnType<typeof useWorkspace>) {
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
  views,
  view,
  catalog,
  id,
  navigate,
  history,
  refresh,
}: ReturnType<typeof useWorkspace>) {
  return (
    <S.Side inert={!!operation}>
      {views.length > 1 && (
        <Tabs value={view}>
          {views.map((tab) => (
            <Tab
              key={tab}
              value={tab}
              label={tab + 's'}
              onClick={() => {
                if (view !== tab) navigate(first(catalog, tab));
              }}
            />
          ))}
        </Tabs>
      )}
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
  const [operation, setOperation] = useState<LoadingLabel>();
  const [error, fail] = useState('');

  async function execute(label: LoadingLabel, work: () => Promise<void>) {
    setOperation(label);
    fail('');
    try {
      await work();
    } catch (reason) {
      fail(String(reason));
    } finally {
      setOperation(undefined);
    }
  }

  return { operation, error, fail, execute };
}
