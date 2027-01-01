import { useMemo, useState } from 'react';

import { validName } from '@/_components/design/ontology';
import { ApiError, type KnowledgeView, saveOntology } from '@/api/http';
import { ontologyPath } from '@/api/routes';
import { useReplace } from '@/route';
import { loadError } from '@/store/app';

import { type Draft, type Issue, prepare, startDraft } from './draft';

export type Selection = 'guide' | 'display' | { type: string } | { relation: number };

export type EditorProps = {
  view: KnowledgeView;
  name: string;
  close: () => void;
  reload: () => void;
};

function nameError(view: KnowledgeView, name: string) {
  if (!name) return 'Name the ontology.';
  if (Object.keys(view.ontologies).some((key) => key.toLowerCase() === name.toLowerCase()))
    return `The ontology “${name}” already exists.`;
  if (!validName(name))
    return 'Start with a letter or digit. Use up to 64 letters, digits, spaces, hyphens or underscores.';
}

export function first(model: Draft): Selection {
  const type = model.relations[0]?.from ?? Object.keys(model.types)[0];
  return type ? { type } : 'guide';
}

function useSave({ view, name, reload, close }: EditorProps, changed: boolean) {
  const [busy, setBusy] = useState(false);
  const [failure, setFailure] = useState<{ message: string; stale: boolean }>();
  const replace = useReplace();
  const stale = changed || !!failure?.stale;
  const blocked = busy || stale;
  const error = stale
    ? 'The ontology changed while you were editing. Copy any edits you want to keep, then discard your draft to see the latest version.'
    : failure?.message;

  async function persist(
    ontology: string,
    definition: KnowledgeView['ontologies'][string],
    saved: () => void,
  ) {
    const revision = view.ontology_revisions[name] ?? 'new';
    setBusy(true);
    setFailure(undefined);
    try {
      await saveOntology({ revision, ontology, definition });
      saved();
      if (!name) replace(ontologyPath(ontology));
      close();
      reload();
    } catch (reason) {
      setFailure({
        message: loadError(reason),
        stale: !!name && reason instanceof ApiError && reason.kind === 'aborted',
      });
    } finally {
      setBusy(false);
    }
  }

  return {
    busy,
    blocked,
    error,
    persist,
    stale: failure?.stale,
    clear: () => {
      setFailure(undefined);
    },
  };
}

export function useOntologyEdit(props: EditorProps) {
  const { view, name, reload, close } = props;
  const definition = view.ontologies[name];
  const revision = view.ontology_revisions[name] ?? 'new';
  const base = useMemo(() => startDraft(definition), [definition]);
  const [draft, setDraft] = useState<{ model: Draft; revision: string }>();
  const [title, setTitle] = useState(name);
  const [selected, select] = useState<Selection>(() => first(base));
  const [issue, show] = useState<Issue>();
  const model = draft?.model ?? base;
  const ontology = title.trim();
  const dirty = !!draft || title !== name;
  const changed = draft && draft.revision !== revision;

  const { busy, blocked, error, persist, stale, clear } = useSave(props, !!changed);

  function update(next: Draft) {
    setDraft({ model: next, revision: draft?.revision ?? revision });
    show(undefined);
    if (!blocked) clear();
  }

  function discard() {
    setDraft(undefined);
    setTitle(name);
    show(undefined);
    select(first(base));
    if (stale) reload();
    clear();
    close();
  }

  function invalid(problem: Issue) {
    if (typeof problem.at === 'number') select({ relation: problem.at });
    else if (problem.at === 'display') select('display');
    else if (problem.chosen) select({ type: problem.chosen });
    else select('guide');
    show(problem);
  }

  async function save() {
    if (blocked) return;
    const message = !name && nameError(view, ontology);
    if (message) {
      invalid({ at: 'name', error: message });
      return;
    }
    const result = prepare(model);
    if ('error' in result) {
      invalid(result);
      return;
    }

    await persist(ontology, result.definition, () => {
      setDraft(undefined);
    });
  }

  return {
    model,
    update,
    dirty,
    selected,
    select,
    busy,
    blocked,
    issue,
    error,
    discard,
    save,
    title,
    rename: (value: string) => {
      setTitle(value);
      show(undefined);
      if (!blocked) clear();
    },
  };
}

export type Editing = Omit<ReturnType<typeof useOntologyEdit>, 'select'> & {
  select: (selection: Selection) => void;
};
