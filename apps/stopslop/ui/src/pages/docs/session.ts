import { useContext, useEffect, useEffectEvent, useRef, useState } from 'react';

import type { LoadingLabel } from '@/_components/loading';
import { docsAddress, documentLink } from '@/api/routes';
import { draftGuard, useReplace, useRoute } from '@/route';
import { ProjectVersion } from '@/store/app';

import {
  type Catalog,
  dirty,
  type Document,
  list,
  managedRun,
  read,
  reconcile,
  save,
  type Session,
  slug,
  start,
  type Template,
} from './model';

function include(catalog: Catalog, current: Document) {
  const documents = catalog.documents.filter((item) => item.id !== current.id);
  documents.push(current);
  documents.sort((a, b) => a.id.localeCompare(b.id));
  return { ...catalog, documents };
}

type Task = { kind: 'read'; id?: string } | { kind: 'save' };

function useTask() {
  const [message, report] = useState('');
  const [task, setTask] = useState<Task>({ kind: 'read' });
  const [busy, setBusy] = useState(true);
  const lock = useRef(false);

  async function run(next: Task, work: () => Promise<void>) {
    if (lock.current) return;
    lock.current = true;
    setTask(next);
    setBusy(true);
    report('');
    try {
      await work();
    } catch (error) {
      report(String(error));
    } finally {
      lock.current = false;
      setBusy(false);
    }
  }

  const label: LoadingLabel = task.kind === 'save' ? 'Saving document…' : 'Loading document…';
  return { task, busy, operation: busy ? label : undefined, message, report, run };
}

function useNavigation(load: () => void) {
  const replace = useReplace();
  const { section, detail } = useRoute();
  const version = useContext(ProjectVersion);
  const refresh = useEffectEvent(load);
  useEffect(() => {
    const timer = window.setTimeout(() => {
      refresh();
    }, 0);
    return () => {
      window.clearTimeout(timer);
    };
  }, [version]);

  function select(id?: string) {
    if (section === 'docs') replace(id ? documentLink(id).slice(1) : '/docs');
  }

  return {
    select,
    requested: section === 'docs' ? slug(docsAddress(section, detail).key) : undefined,
  };
}

function destination(data: Catalog, requested: string | undefined, readOnly: boolean) {
  const goal = data.documents.find((doc) => doc.id === 'goal');
  if (requested === 'goal' && !goal && !readOnly) return null;
  if (requested) return requested;
  return (goal ?? data.documents.find((doc) => !managedRun(doc)) ?? data.documents[0])?.id;
}

function goalDraft(templates: Template[]) {
  const template = templates.find((item) => item.id === 'goal');
  return template && start(template);
}

export function useDocuments(readOnly: boolean, items: Template[]) {
  const [catalog, setCatalog] = useState<Catalog>({ documents: [], templates: [], folders: [] });
  const [current, change] = useState<Session | 'new-goal'>();
  const session = current === 'new-goal' ? goalDraft(items) : current;
  const { task, busy, operation, message, report, run } = useTask();
  const selected = session?.base?.id;
  const { select, requested } = useNavigation(load);
  const modified = !!session && dirty(session);

  function create(template: Template) {
    if (!draftGuard.canLeave(modified)) return;
    report('');
    change(start(template));
    select();
  }

  function load(id?: string) {
    void run({ kind: 'read', id }, async () => {
      const data = { ...(await list()), templates: items };
      setCatalog(data);
      if (session && !selected && id === undefined) return;
      const refresh = !!selected && !id;
      const target = destination(data, id ?? selected ?? requested, readOnly || refresh);
      if (target === null) {
        change('new-goal');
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
    if (id === selected || busy || !draftGuard.canLeave(modified)) return;
    load(id);
  }

  function retry() {
    if (task.kind !== 'read') return;
    if (task.id) open(task.id);
    else load();
  }

  function submit() {
    if (!session || session.incoming) return;
    void run({ kind: 'save' }, async () => {
      const result = await save(session);
      if (result.error) {
        setCatalog({ ...catalog, folders: result.folders });
        report(String(result.error));
        return;
      }
      const { folders = catalog.folders, ...next } = result;
      change(next);
      setCatalog(include({ ...catalog, folders }, next.incoming ?? next.base));
      select(next.base.id);
    });
  }

  return {
    modified,
    awaitingGoal: current === 'new-goal' && !session,
    saving: busy && task.kind === 'save',
    catalog: { ...catalog, templates: items },
    session,
    selected,
    busy,
    operation,
    retry: task.kind === 'read' ? retry : undefined,
    message,
    create,
    open,
    change,
    submit,
  };
}
