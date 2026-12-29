import { Checkbox, FormControlLabel, TextField } from '@mui/material';

import { Markdown } from '@/_components/markdown';

import type { Catalog, Document, Kind, Task } from './model';
import { DefinitionName, SkillPicker } from './picker';
import * as S from './styles';
import { consolidation, needsDesigner, sectionText, taskSections } from './task';

type FieldsProps = {
  kind: Kind;
  value: Document;
  existing: boolean;
  change: (patch: Partial<Document>) => void;
  catalog: Catalog;
  resetVersion: number;
};

export function Fields({ kind, value, existing, change, catalog, resetVersion }: FieldsProps) {
  return (
    <S.Fields data-kind={kind}>
      {!existing && (
        <DefinitionName
          {...{ kind, catalog }}
          id={value.id}
          change={(id) => {
            change({ id });
          }}
        />
      )}
      {'body' in value ? (
        <Markdown
          label="Skill instructions"
          value={value.body}
          onChange={(body) => {
            change({ body });
          }}
        />
      ) : (
        <TextField
          label={kind === 'task' ? 'Task description' : 'Workflow description'}
          size={kind === 'task' ? 'small' : undefined}
          multiline
          maxRows={kind === 'task' ? 2 : undefined}
          value={value.description}
          onChange={(e) => {
            change({ description: e.target.value });
          }}
        />
      )}
      {'goal' in value && <TaskFields task={value} {...{ catalog, change, resetVersion }} />}
    </S.Fields>
  );
}

function delegationRule(task: Task, catalog: Catalog) {
  if (needsDesigner(task.id)) return 'fresh agent required';
  if (!task.delegate) return task.id === consolidation ? 'coordinator only' : undefined;
  const workflow = catalog.workflows.find((flow) =>
    flow.steps.some((step) => step.parallel && step.tasks.includes(task.id)),
  );
  if (workflow) return `required by a parallel stage in ${workflow.id}`;
}

function TaskFields({
  task,
  catalog,
  change,
  resetVersion,
}: {
  task: Task;
  catalog: Catalog;
  change: (patch: Partial<Task>) => void;
  resetVersion: number;
}) {
  const rule = delegationRule(task, catalog);
  return (
    <>
      <S.TaskOptions>
        <SkillPicker
          skills={catalog.skills}
          value={task.skills}
          change={(values) => {
            change({ skills: values });
          }}
        />
        <FormControlLabel
          disabled={!!rule}
          control={
            <Checkbox
              size="small"
              checked={needsDesigner(task.id) || task.delegate}
              onChange={(e) => {
                change({ delegate: e.target.checked });
              }}
            />
          }
          label={rule ? `Delegate task (${rule})` : 'Delegate task'}
        />
      </S.TaskOptions>
      <Markdown
        label="Task details"
        reset={resetVersion}
        sections={taskSections.map(({ key, ...section }) => ({
          ...section,
          value: sectionText(task, key),
          onChange: (text) => {
            change({ [key]: text });
          },
        }))}
      />
    </>
  );
}
