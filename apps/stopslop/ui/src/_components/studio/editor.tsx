import { Button } from '@mui/material';
import { useState } from 'react';

import { trimWhitespaceEnd } from '@/_components/markdown/whitespace';

import { Fields } from './fields';
import { Graph } from './graph';
import {
  blank,
  type Catalog,
  type Document,
  exampleLabels,
  type Kind,
  part,
  records,
  type Step,
  type Task,
  validId,
} from './model';
import { Start } from './runs';
import * as S from './styles';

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

function stageIssue(steps: Step[]) {
  if (!steps.length || steps.some((step) => !step.tasks.length))
    return 'Add at least one task per stage';
  const names = steps.map((step) => step.name);
  if (!names.every((name) => part.test(name)))
    return 'Use lowercase stage names with digits, - or _';
  if (new Set(names).size !== names.length) return 'Use unique stage names';
  return '';
}

function taskIssue(task: Task) {
  if (![task.description, task.when, task.goal, task.done].every((text) => text.trim()))
    return 'Complete the description, when to use the task, instructions and completion criteria';
  const lines = task.example
    .split('\n')
    .map((line) => trimWhitespaceEnd(line).replace(/^ {1,3}/u, ''))
    .filter(Boolean);
  if (
    lines.length !== exampleLabels.length ||
    !exampleLabels.every((label, i) => lines[i]?.startsWith(label + ' '))
  )
    return `Use three worked example bullets in order (${exampleLabels.join(', ')}). Indent with 0–3 spaces (no tabs). Add text after each label.`;
  return '';
}

export function Editor({ catalog, kind, original, group, save, remove, start, dirty }: Props) {
  const base = original ?? blank(kind, group);
  const [value, set] = useState(base);
  const changed = JSON.stringify(value) !== JSON.stringify(base);
  const change = (next: Document) => {
    set(next);
    dirty(JSON.stringify(next) !== JSON.stringify(base));
  };
  const workflow = 'steps' in value;

  function validationMessage() {
    if (!validId(value.id, kind)) return 'Enter a valid name';
    if (!original && records(catalog, kind).some((item) => item.id === value.id))
      return 'Name already in use';
    if ('goal' in value) return taskIssue(value);
    return workflow ? stageIssue(value.steps) : '';
  }

  const issue = validationMessage();
  const skills = catalog.skills.map((skill) => skill.id);
  const Container = workflow ? 'div' : S.Scroll;
  return (
    <S.Editor>
      <S.Bar>
        <h2>{original?.id ?? 'New ' + kind}</h2>
        <S.Actions>
          {original && (
            <Button
              color="error"
              onClick={() => {
                if (confirm('Delete ' + original.id + '?')) remove(original.id);
              }}
            >
              Delete
            </Button>
          )}
          {changed && (
            <Button
              onClick={() => {
                change(base);
              }}
            >
              Reset
            </Button>
          )}
          <Button
            variant="contained"
            disabled={!changed || !!issue}
            onClick={() => {
              save(value);
            }}
          >
            Save {kind}
          </Button>
        </S.Actions>
      </S.Bar>
      {issue && <S.Hint>{issue}</S.Hint>}
      <Container>
        <Fields {...{ kind, value, change, skills }} existing={!!original} />
      </Container>
      {workflow && (
        <>
          <Graph
            workflow={value}
            tasks={catalog.tasks}
            change={(steps) => {
              change({ ...value, steps });
            }}
          />
          {original && !changed ? (
            <Start name={value.id} start={start} />
          ) : (
            <S.Hint>Save the workflow to start a run.</S.Hint>
          )}
        </>
      )}
    </S.Editor>
  );
}
