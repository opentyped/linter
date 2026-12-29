import { Checkbox, FormControlLabel, TextField } from '@mui/material';

import { Markdown } from '@/_components/markdown';

import type { Catalog, Document, Kind, Skill, Task } from './model';
import { DefinitionName, SkillPicker } from './picker';
import * as S from './styles';
import { needsDesigner, sectionText, taskSections } from './task';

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
      {'goal' in value && (
        <TaskFields task={value} skills={catalog.skills} {...{ change, resetVersion }} />
      )}
    </S.Fields>
  );
}

function TaskFields({
  task,
  skills,
  change,
  resetVersion,
}: {
  task: Task;
  skills: Skill[];
  change: (patch: Partial<Task>) => void;
  resetVersion: number;
}) {
  const required = needsDesigner(task.id);
  return (
    <>
      <S.TaskOptions>
        <SkillPicker
          skills={skills}
          value={task.skills}
          change={(values) => {
            change({ skills: values });
          }}
        />
        <FormControlLabel
          disabled={required}
          control={
            <Checkbox
              size="small"
              checked={required || task.delegate}
              onChange={(e) => {
                change({ delegate: e.target.checked });
              }}
            />
          }
          label={required ? 'Delegate task (fresh agent required)' : 'Delegate task'}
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
