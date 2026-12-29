import { Button } from '@mui/material';
import { useId, useLayoutEffect, useRef, useState } from 'react';

import { trimWhitespace } from '@/_components/markdown/whitespace';

import { Fields } from './fields';
import { Graph } from './graph';
import {
  blank,
  type Catalog,
  type Document,
  type Kind,
  nameLimit,
  parallelTasks,
  part,
  records,
  type Task,
  validId,
  type Workflow,
} from './model';
import { Start } from './runs';
import * as S from './styles';
import { consolidation, needsDesigner, taskIssue } from './task';

type Props = {
  catalog: Catalog;
  kind: Kind;
  original?: Document;
  group: string;
  save: (value: Document) => void;
  remove: (id: string) => void;
  start: (request: string, mode: string) => void;
  dirty: (changed: boolean) => void;
};

function stageIssue({ id, steps, description }: Workflow, tasks: Task[]) {
  if (!steps.length || steps.some((step) => !step.tasks.length))
    return 'Add at least one task per stage';
  const names = steps.map((step) => step.name);
  if (!names.every((name) => part.test(name)))
    return 'Use lowercase stage names with digits, - or _';
  if (new Set(names).size !== names.length) return 'Use unique stage names';
  if (names.some((name) => name.length > nameLimit))
    return `Use at most ${nameLimit} characters per stage name.`;
  const eligible = new Set(parallelTasks(id, tasks).map((task) => task.id));
  for (const step of steps) {
    if (!step.parallel) continue;
    const ordered = step.tasks.find((task) => !eligible.has(task));
    if (ordered) return `Turn off parallel execution in ${step.name} or remove ${ordered}.`;
  }
  return trimWhitespace(description) ? '' : 'Add a workflow description.';
}

function useDraft(base: Document, dirty: Props['dirty']) {
  const [value, set] = useState(base);
  const [resetVersion, bump] = useState(0);
  const changed = JSON.stringify(value) !== JSON.stringify(base);
  const previous = useRef(false);
  useLayoutEffect(() => {
    if (previous.current !== changed) {
      previous.current = changed;
      dirty(changed);
    }
  }, [changed, dirty]);

  return {
    value,
    changed,
    resetVersion,
    reset: () => {
      set(base);
      bump((version) => version + 1);
    },
    change: (patch: Partial<Document>) => {
      // Separate CodeMirror views can report changes in the same render batch.
      set((current) => ({ ...current, ...patch }));
    },
  };
}

function DeleteDefinition({ original, kind, remove }: Pick<Props, 'original' | 'kind' | 'remove'>) {
  const hint = useId();
  if (!original) return null;
  const reserved = kind === 'task' && original.id === consolidation;
  return (
    <>
      {reserved && <small id={hint}>Required at the end of every stage</small>}
      <Button
        color="error"
        disabled={reserved}
        aria-describedby={reserved ? hint : undefined}
        onClick={() => {
          if (confirm('Delete ' + original.id + '?')) remove(original.id);
        }}
      >
        Delete
      </Button>
    </>
  );
}

export function Editor({ catalog, kind, original, group, save, remove, start, dirty }: Props) {
  const { value, changed, change, reset, resetVersion } = useDraft(
    original ?? blank(kind, group),
    dirty,
  );
  const workflow = 'steps' in value;

  function validate() {
    if (value.id.length > nameLimit) return `Use at most ${nameLimit} characters for the ID.`;
    if (!validId(value.id, kind)) return 'Enter a valid name';
    if (!original && records(catalog, kind).some((item) => item.id === value.id))
      return 'Name already in use';
    if ('goal' in value) {
      if (value.id === consolidation && value.delegate)
        return 'Turn off delegation for the coordinator summary.';
      return taskIssue(value);
    }
    return workflow ? stageIssue(value, catalog.tasks) : '';
  }

  const hint = useId();
  const issue = validate();
  const Container = workflow ? 'div' : S.Scroll;
  return (
    <S.Editor>
      <S.Bar>
        <h2>{original?.id ?? 'New ' + kind}</h2>
        <S.Actions>
          <DeleteDefinition {...{ original, kind, remove }} />
          {changed && <Button onClick={reset}>Reset</Button>}
          <Button
            variant="contained"
            aria-describedby={issue ? hint : undefined}
            disabled={!changed || !!issue}
            onClick={() => {
              save(
                'goal' in value && needsDesigner(value.id) ? { ...value, delegate: true } : value,
              );
            }}
          >
            Save {kind}
          </Button>
        </S.Actions>
      </S.Bar>
      <S.Hint id={hint} aria-live="polite">
        {issue}
      </S.Hint>
      <Container>
        <Fields {...{ kind, value, change, catalog, resetVersion }} existing={!!original} />
      </Container>
      {workflow && (
        <>
          <Graph
            workflow={value}
            tasks={catalog.tasks}
            change={(steps) => {
              change({ steps });
            }}
          />
          {original && !changed && !issue ? (
            <Start name={value.id} start={start} />
          ) : (
            <S.Hint>Save the workflow to start a run.</S.Hint>
          )}
        </>
      )}
    </S.Editor>
  );
}
