import * as S from "./styles";
import { Alert, Button, LinearProgress, Snackbar, Tab, Tabs } from "@mui/material";
import { useState, useEffect } from "react";
import { Editor } from "./editor";
import { Library, records, type View } from "./library";
import { api, type Catalog, type Document, type Run } from "./model";
import { Status } from "./runs";

type Props = { views: [View, ...View[]] };
type Selection = { view: View; id?: string | number; group?: string };
export function Studio({ views }: Props) {
  const [catalog, set] = useState<Catalog>();
  const [error, fail] = useState("");
  const [attempt, retry] = useState(0);
  useEffect(() => {
    let live = true;
    void api<Catalog>("catalog").then(
      (data) => {
        if (live) set(data);
      },
      (reason: unknown) => {
        if (live) fail(String(reason));
      },
    );
    return () => {
      live = false;
    };
  }, [attempt]);
  if (!catalog)
    return error ? (
      <Alert
        severity="error"
        action={
          <Button
            onClick={() => {
              fail("");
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

async function saveDefinition(item: Document) {
  const reply = await api<{ result: string }>("tools/catalog_save", { item });
  return JSON.parse(reply.result) as Document;
}

function first(catalog: Catalog, view: View): Selection {
  return { view, id: records(catalog, view)[0]?.id };
}
function useWorkspace(views: Props["views"], initial: Catalog) {
  const [catalog, set] = useState(initial);
  const [selection, select] = useState(first(initial, views[0]));
  const [revision, bump] = useState(0);
  const [dirty, edit] = useState(false);
  const { busy, error, fail, execute } = useRequest();
  const [message, notify] = useState("");
  const { view, id, group = "" } = selection;
  const item = records(catalog, view).find((d) => d.id === id);
  function navigate(next: Selection) {
    if (dirty && !confirm("Discard unsaved changes?")) return;
    edit(false);
    fail("");
    select(next);
    bump((n) => n + 1);
  }
  function write(value: Document, remove = false) {
    void execute(async () => {
      const path = "catalog/" + view;
      const key = view === "skill" ? "skills" : view === "task" ? "tasks" : "workflows";
      const others = records(catalog, view).filter((d) => d.id !== value.id);
      if (remove) await api(path + "/" + value.id, {}, true);
      const saved = remove ? undefined : await saveDefinition(value);
      const data = {
        ...catalog,
        [key]: saved
          ? [saved, ...others].sort((a, b) => String(a.id).localeCompare(String(b.id)))
          : others,
      };
      set(data);
      bump((n) => n + 1);
      edit(false);
      select(saved ? { view, id: saved.id } : first(data, view));
      notify(remove ? "Deleted " + value.id : "Saved " + value.id);
    });
  }
  function run(action: string, body: unknown) {
    void execute(async () => {
      const result = await api<Run>("run/" + action, body);
      set({ ...catalog, runs: [result, ...catalog.runs.filter((r) => r.id !== result.id)] });
      select({ view: "run", id: result.id });
      if (action === "apply")
        notify("Specification applied. Verify the lock and coverage before marking done.");
    });
  }
  function refresh() {
    void execute(async () => {
      const data = await api<Catalog>("catalog");
      set(data);
      if (!data.runs.some((r) => r.id === id)) select(first(data, view));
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
    refresh,
    busy,
    error,
    fail,
    edit,
    message,
    notify,
  };
}
function Workspace({ views, initial }: Props & { initial: Catalog }) {
  const state = useWorkspace(views, initial);
  const { revision, catalog, view, id, group, item, navigate, write, run } = state;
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
        {view === "run" ? (
          item && "items" in item ? (
            <Status
              key={item.id}
              run={item}
              apply={() => {
                run("apply", { run: item.id });
              }}
              mark={(body) => {
                run("mark", body);
              }}
            />
          ) : (
            <Button
              onClick={() => {
                navigate(first(catalog, "workflow"));
              }}
            >
              Choose a workflow
            </Button>
          )
        ) : (
          <Editor
            key={revision}
            kind={view}
            original={item && !("items" in item) ? item : undefined}
            {...{ group, catalog }}
            dirty={edit}
            save={write}
            remove={() => {
              if (item && !("items" in item)) write(item, true);
            }}
            start={(request, mode) => {
              run("start", { name: id, request, mode });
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
function Side({ views, view, catalog, id, navigate, refresh }: ReturnType<typeof useWorkspace>) {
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
      <Library
        key={view}
        {...{ catalog, view, selected: id }}
        pick={(id, group) => {
          navigate({ view, id, group });
        }}
      />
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
