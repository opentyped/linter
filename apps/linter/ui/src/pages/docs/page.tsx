import { ProjectVersion, useResource } from "@/store/app";
import styled from "@emotion/styled";
import Tabs from "@mui/material/Tabs";
import Tab from "@mui/material/Tab";
import { Templates } from "./_components/templates";
import { useContext, useEffect, useEffectEvent, useRef, useState } from "react";
import { Editor } from "./_components/editor";
import { Library } from "./_components/library";
import {
  dirty,
  list,
  read,
  reconcile,
  save,
  slug,
  start,
  templates,
  type Catalog,
  type Document,
  type Session,
  type Template,
} from "./model";
import { DocsPage } from "./styles";

function route() {
  const match = /^#\/docs(?:\/(.*))?$/.exec(location.hash);
  if (!match) return;
  try {
    return slug(decodeURIComponent(match[1] ?? ""));
  } catch {
    return match[1];
  }
}

function writeRoute(id?: string) {
  if (route() === undefined) return;
  history.replaceState(history.state, "", id ? "#/docs/" + encodeURIComponent(id) : "#/docs");
}

function include(catalog: Catalog, current: Document) {
  const documents = catalog.documents.filter((item) => item.id !== current.id);
  documents.push(current);
  documents.sort((a, b) => a.id.localeCompare(b.id));
  return { ...catalog, documents };
}

function useTask() {
  const [message, report] = useState("");
  const [busy, setBusy] = useState(false);
  const lock = useRef(false);
  async function run(task: () => Promise<void>) {
    if (lock.current) return;
    lock.current = true;
    setBusy(true);
    report("");
    try {
      await task();
    } catch (error) {
      report(String(error));
    } finally {
      lock.current = false;
      setBusy(false);
    }
  }
  return { busy, message, report, run };
}

function useNavigation(load: () => void, open: (id: string) => void) {
  // Workspace re-renders on hash changes. Internal selections use replaceState.
  const version = useContext(ProjectVersion);
  const lastVersion = useRef(version);
  const hash = location.hash;
  const prior = useRef<string | undefined>(undefined);
  const navigate = useEffectEvent(() => {
    const refresh = version !== lastVersion.current;
    lastVersion.current = version;
    if (hash === prior.current && !refresh) return;
    const initial = prior.current === undefined;
    prior.current = hash;
    const id = route();
    if (initial || refresh) load();
    else if (id !== undefined) open(id);
  });
  useEffect(() => {
    const timer = window.setTimeout(() => {
      navigate();
    }, 0);
    return () => {
      clearTimeout(timer);
    };
  }, [hash, version]);
  return (id?: string) => {
    if (location.hash !== hash) return;
    writeRoute(id);
    prior.current = location.hash;
  };
}

function destination(data: Catalog, requested: string | undefined, readOnly: boolean) {
  const goal = data.documents.find((doc) => doc.id === "goal");
  const target =
    requested === "" || requested === undefined ? (goal ?? data.documents[0])?.id : requested;
  if (target === "goal" && !goal && !readOnly) {
    const template = data.templates.find((item) => item.id === "goal");
    if (template) return start(template);
  }
  return target;
}

function useDocuments(readOnly: boolean, items: Template[]) {
  const [catalog, setCatalog] = useState<Catalog>({ documents: [], templates: [], packages: [] });
  const [session, change] = useState<Session>();
  const { busy, message, report, run } = useTask();
  const selected = session?.base?.id;
  const select = useNavigation(load, open);
  function canLeave() {
    return !session || !dirty(session) || confirm("Discard unsaved document changes?");
  }
  function create(template: Template) {
    if (!canLeave()) return;
    report("");
    change(start(template));
    select();
  }
  function load(id?: string) {
    void run(async () => {
      const data = { ...(await list()), templates: items };
      setCatalog(data);
      if (session && !selected && id === undefined) return;
      const target = destination(data, id ?? selected ?? route(), readOnly || (!!selected && !id));
      if (typeof target === "object") {
        change(target);
        return;
      }
      if (!target) return;
      const current = await read(target);
      setCatalog(include(data, current));
      if (session && selected === current.id) change(reconcile(session, current));
      else change({ base: current, draft: current });
      select(current.id);
    });
  }
  function open(id: string) {
    if (id === selected) return;
    if (busy || !canLeave()) {
      select(selected);
      return;
    }
    load(id);
  }
  function submit() {
    if (!session || session.incoming) return;
    void run(async () => {
      const result = await save(session);
      if (result.error) {
        setCatalog({ ...catalog, packages: result.packages });
        report(String(result.error));
        return;
      }
      const { packages = catalog.packages, ...next } = result;
      change(next);
      setCatalog(include({ ...catalog, packages }, next.incoming ?? next.base));
      select(next.base.id);
    });
  }
  useUnloadGuard(!!session && dirty(session));
  return {
    catalog,
    session,
    selected,
    busy,
    message,
    create,
    open,
    change,
    submit,
  };
}

function useUnloadGuard(enabled: boolean) {
  useEffect(() => {
    if (!enabled) return;
    const guard = (event: BeforeUnloadEvent) => {
      event.preventDefault();
    };
    window.addEventListener("beforeunload", guard);
    return () => {
      window.removeEventListener("beforeunload", guard);
    };
  }, [enabled]);
}

const Workspace = styled.div`
  display: grid;
  grid-template-rows: auto minmax(0, 1fr);
  height: 100%;
  > .MuiTabs-root {
    background: var(--surface);
    border-bottom: 1px solid var(--line);
  }
`;

type Mode = "read" | "save" | "templates" | "workspace";
export function Docs({ mode = "workspace" }: { mode?: Mode } = {}) {
  const { data, error } = useResource(
    templates,
    useContext(ProjectVersion),
    mode !== "read",
    "session",
  );
  if (mode === "read") return <DocumentWorkspace mode={mode} items={[]} />;
  if (error) return <p role="alert">{error}</p>;
  if (!data) return <p role="status">Loading templates…</p>;
  if (mode === "templates") return <Templates templates={data} />;
  return <DocumentWorkspace mode={mode} items={data} />;
}

function DocumentWorkspace({ mode, items }: { mode: Mode; items: Template[] }) {
  const readOnly = mode === "read";
  const state = useDocuments(readOnly, items);
  const [tab, select] = useState("documents");
  const documents = <Documents state={state} readOnly={readOnly} />;
  if (mode !== "workspace") return documents;
  return (
    <Workspace>
      <Tabs
        value={tab}
        aria-label="Docs"
        onChange={(_, value: string) => {
          select(value);
        }}
      >
        <Tab label="Documents" value="documents" />
        <Tab label="Templates" value="templates" />
      </Tabs>
      {tab === "documents" ? documents : <Templates templates={items} />}
    </Workspace>
  );
}

function Documents({
  state,
  readOnly,
}: {
  state: ReturnType<typeof useDocuments>;
  readOnly: boolean;
}) {
  const { session, selected, catalog, message, busy } = state;
  return (
    <DocsPage aria-busy={busy}>
      <Library {...catalog} {...state} readOnly={readOnly} />
      <div className="docs-work">
        {message && <div role="alert">{message}</div>}
        {session ? (
          <Editor
            readOnly={readOnly}
            key={selected ?? "new:" + session.draft.template}
            {...state}
            session={session}
          />
        ) : (
          <p role="status">{busy ? "Loading documents…" : "Select a document to view it."}</p>
        )}
      </div>
    </DocsPage>
  );
}
