import * as S from "./styles";
import { Alert, Button, LinearProgress, Snackbar, Tab, Tabs } from "@mui/material";
import { useState } from "react";
import { Editor } from "./editor";
import { Library, records, type View } from "./library";
import {
  deleteDefinition,
  executeRun,
  readCatalog,
  saveDefinition,
  type Catalog,
  type Document,
  type RunCommand,
} from "./model";
import { useHistory, useRead } from "./history";
import { Status } from "./runs";
import { useRejectedMark } from "./recovery";

type Props = { views: [View, ...View[]] };
type Selection = { view: View; id?: string | number; group?: string };
export function Studio({ views }: Props) {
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
      <LinearProgress />
    );
  return <Workspace views={views} initial={catalog} />;
}

function first(catalog: Catalog, view: View): Selection {
  return { view, id: view === "run" ? undefined : records(catalog, view)[0]?.id };
}
function useWorkspace(views: Props["views"], initial: Catalog) {
  const [catalog, set] = useState(initial);
  const [selection, select] = useState(first(initial, views[0]));
  const [revision, bump] = useState(0);
  const [dirty, edit] = useState(false);
  const { busy, error, fail, execute } = useRequest();
  const [message, notify] = useState("");
  const { notice, recover } = useRejectedMark();
  const { view, id, group = "" } = selection;
  const history = useHistory(view === "run", typeof id === "number" ? id : undefined);
  const item = view === "run" ? undefined : records(catalog, view).find((d) => d.id === id);
  function navigate(next: Selection) {
    if (dirty && !confirm("Discard unsaved changes?")) return;
    edit(false);
    fail("");
    if (view === "run" && next.id !== history.id) history.clearDetail();
    select(next);
    bump((n) => n + 1);
  }
  function write(value: Document, remove = false) {
    void execute(async () => {
      if (view === "run") return;
      const key = view === "skill" ? "skills" : view === "task" ? "tasks" : "workflows";
      const others = records(catalog, view).filter((d) => d.id !== value.id);
      if (remove) await deleteDefinition(view, value.id);
      const saved = remove ? undefined : await saveDefinition(view, value);
      const data = {
        ...catalog,
        [key]: saved ? [saved, ...others].sort((a, b) => a.id.localeCompare(b.id)) : others,
      };
      set(data);
      bump((n) => n + 1);
      edit(false);
      select(saved ? { view, id: saved.id } : first(data, view));
      notify(remove ? "Deleted " + value.id : "Saved " + value.id);
    });
  }
  function run(command: RunCommand) {
    void execute(async () => {
      const result = await executeRun(command).catch((error: unknown) => {
        if (command.action !== "mark" || !recover(error, command.body)) throw error;
        select({ view: "run", id: command.body.run });
        history.refresh();
      });
      if (!result) return;
      history.accept(result);
      select({ view: "run", id: result.id });
      if (command.action === "apply")
        notify("Specification applied. Verify the lock and coverage before marking done.");
    });
  }
  return {
    revision,
    views,
    catalog,
    view,
    id,
    group,
    item,
    navigate,
    write,
    run,
    history,
    refresh: () => {
      select({ view: "run", id: history.id ?? id });
      history.refresh();
    },
    busy,
    error,
    fail,
    edit,
    message,
    notice,
    notify,
  };
}
function Workspace({ views, initial }: Props & { initial: Catalog }) {
  const state = useWorkspace(views, initial);
  const { revision, catalog, view, id, group, item, write, run } = state;
  const { busy, error, fail, edit, message, notify } = state;
  return (
    <S.Root inert={busy} aria-busy={busy}>
      <Side {...state} />
      <S.Main>
        {busy && <LinearProgress />}
        {error && (
          <Alert
            severity="error"
            onClose={() => {
              fail("");
            }}
          >
            {error}
          </Alert>
        )}
        {view === "run" && state.notice}
        {view === "run" ? (
          <RunPanel {...state} />
        ) : (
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
              if (typeof id === "string")
                run({ action: "start", body: { name: id, request, mode } });
            }}
          />
        )}
      </S.Main>
      <Snackbar
        open={!!message}
        message={message}
        autoHideDuration={2400}
        onClose={() => {
          notify("");
        }}
      />
    </S.Root>
  );
}
function RunPanel({ history, refresh, navigate, catalog, run }: ReturnType<typeof useWorkspace>) {
  if (history.error)
    return (
      <Alert severity="error" action={<Button onClick={refresh}>Retry</Button>}>
        {history.error}
      </Alert>
    );
  if (history.loading) return <LinearProgress />;
  const detail = history.data;
  if (!detail)
    return (
      <Button
        onClick={() => {
          navigate(first(catalog, "workflow"));
        }}
      >
        Choose a workflow
      </Button>
    );
  return (
    <Status
      key={detail.id}
      run={detail}
      apply={() => {
        run({ action: "apply", body: { run: detail.id } });
      }}
      mark={(body) => {
        run({ action: "mark", body });
      }}
    />
  );
}

function Side({
  views,
  view,
  catalog,
  id,
  navigate,
  history,
  refresh,
}: ReturnType<typeof useWorkspace>) {
  return (
    <S.Side>
      {views.length > 1 && (
        <Tabs value={view}>
          {views.map((tab) => (
            <Tab
              key={tab}
              value={tab}
              label={tab + "s"}
              onClick={() => {
                if (view !== tab) navigate(first(catalog, tab));
              }}
            />
          ))}
        </Tabs>
      )}
      {(view !== "run" || history.runs.length > 0 || (!history.loading && !history.error)) && (
        <Library
          key={view}
          {...{ catalog, view, runs: history.runs, selected: view === "run" ? history.id : id }}
          pick={(id, group) => {
            navigate({ view, id, group });
          }}
        />
      )}
      {view === "run" && <Button onClick={refresh}>Refresh runs</Button>}
    </S.Side>
  );
}
function useRequest() {
  const [busy, wait] = useState(false);
  const [error, fail] = useState("");
  async function execute(work: () => Promise<void>) {
    wait(true);
    fail("");
    try {
      await work();
    } catch (reason) {
      fail(String(reason));
    } finally {
      wait(false);
    }
  }
  return { busy, error, fail, execute };
}
