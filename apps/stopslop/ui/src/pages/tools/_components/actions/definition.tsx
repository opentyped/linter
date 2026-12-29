import { Button } from '@mui/material';
import { lazy, Suspense, useId, useState } from 'react';

import { Loading } from '@/_components/loading';
import { trimWhitespace } from '@/_components/markdown/whitespace';
import { Fields } from '@/_components/studio/fields';
import {
  blank,
  type Catalog,
  type Document,
  type Kind,
  records,
  type Step,
  validId,
} from '@/_components/studio/model';
import { consolidation, needsDesigner, taskIssue } from '@/_components/studio/task';

import type { Submit } from './model';
import * as S from './styles';

const Graph = lazy(async () => ({ default: (await import('@/_components/studio/graph')).Graph }));

type Draft = { value: Document; original?: Document };

function modified({ value, original }: Draft, kind: Kind) {
  return JSON.stringify(value) !== JSON.stringify(original ?? blank(kind));
}

function stageIssue(steps: Step[]) {
  if (!steps.length) return 'Add at least one stage.';
  const names = new Set<string>();
  for (const step of steps) {
    if (!validId(step.name, 'workflow') || step.name.length > 120)
      return 'Use 1–120 lowercase letters, digits, - or _ for each stage name.';
    if (names.has(step.name)) return 'Use a different name for each stage.';
    names.add(step.name);
    if (!step.tasks.length) return 'Add a task to ' + step.name + '.';
  }
}

function issueFor({ value, original }: Draft, catalog: Catalog, kind: Kind) {
  if (!validId(value.id, kind)) return 'Enter a valid ' + kind + ' ID.';
  if (value.id.length > 120) return 'Use at most 120 characters for the ID.';
  if (!original && records(catalog, kind).some((item) => item.id === value.id))
    return 'This ID is in use. Select the existing definition above to edit it.';
  if ('body' in value) return trimWhitespace(value.body) ? '' : 'Write the skill instructions.';
  if ('steps' in value)
    return trimWhitespace(value.description) ? stageIssue(value.steps) : 'Describe the workflow.';
  if (value.id === consolidation && value.delegate) return 'The coordinator must handle this task.';
  return taskIssue(value);
}

function updated<T extends Document>(items: T[], saved: T) {
  return [...items.filter((item) => item.id !== saved.id), saved].sort((a, b) =>
    a.id.localeCompare(b.id),
  );
}

function include(catalog: Catalog, saved: Document) {
  if ('body' in saved) return { ...catalog, skills: updated(catalog.skills, saved) };
  if ('steps' in saved) return { ...catalog, workflows: updated(catalog.workflows, saved) };
  return { ...catalog, tasks: updated(catalog.tasks, saved) };
}

export function useDefinitions() {
  const [kind, choose] = useState<Kind>('skill');
  const [drafts, set] = useState<Partial<Record<Kind, Draft>>>({});
  const draft = drafts[kind] ?? { value: blank(kind) };
  const changed = modified(draft, kind);
  const unsaved = Object.entries(drafts).some(([key, entry]) => modified(entry, key as Kind));

  function select(original?: Document) {
    set((all) => ({ ...all, [kind]: { original, value: original ?? blank(kind) } }));
  }

  function change(patch: Partial<Document>) {
    set((all) => {
      const current = all[kind] ?? draft;
      return { ...all, [kind]: { ...current, value: { ...current.value, ...patch } } };
    });
  }

  function save(submit: Submit, catalog: Catalog, replace: (catalog: Catalog) => void) {
    const { value } = draft;
    if (!changed || issueFor(draft, catalog, kind)) return;
    if (!confirm('Save ' + value.id + '? This affects future runs only.')) return;
    const item = 'goal' in value && needsDesigner(value.id) ? { ...value, delegate: true } : value;
    submit({ item }, () => {
      replace(include(catalog, item));
      select(item);
    });
  }

  return { kind, choose, draft, changed, unsaved, select, change, save };
}

type Props = ReturnType<typeof useDefinitions> & {
  catalog: Catalog;
  saving: boolean;
  onSave: () => void;
};

export function DefinitionFields({
  kind,
  draft,
  changed,
  select,
  change,
  catalog,
  saving,
  onSave,
}: Props) {
  const [resetVersion, reset] = useState(0);
  const { value, original } = draft;
  const hint = useId();
  const issue = issueFor(draft, catalog, kind);
  return (
    <>
      <S.Editing>
        <Fields {...{ kind, value, change, catalog, resetVersion }} existing={!!original} />
        {'steps' in value && (
          <Suspense fallback={<Loading label="Loading stages…" />}>
            <Graph
              workflow={value}
              tasks={catalog.tasks}
              change={(steps) => {
                change({ steps });
              }}
            />
          </Suspense>
        )}
      </S.Editing>
      {changed && issue && (
        <small id={hint} role="status">
          {issue}
        </small>
      )}
      <S.Links>
        <Button
          disabled={!changed || saving}
          onClick={() => {
            reset((n) => n + 1);
            select(original);
          }}
        >
          Reset
        </Button>
        <Button
          disabled={saving || !changed || !!issue}
          variant="contained"
          aria-describedby={changed && issue ? hint : undefined}
          onClick={onSave}
        >
          Save definition
        </Button>
      </S.Links>
    </>
  );
}
