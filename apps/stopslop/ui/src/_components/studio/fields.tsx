import { Autocomplete, Button, Checkbox, FormControlLabel, TextField } from '@mui/material';

import { Markdown } from '@/_components/markdown';

import type { Document, Kind, Task } from './model';
import { exampleStub, validId } from './model';
import * as S from './styles';

type FieldsProps = {
  kind: Kind;
  value: Document;
  existing: boolean;
  change: (next: Document) => void;
  skills: string[];
};

export function Fields({ kind, value, existing, change, skills }: FieldsProps) {
  const invalid = !validId(value.id, kind);
  return (
    <S.Fields data-kind={kind}>
      {!existing && (
        <TextField
          label={kind === 'workflow' ? 'Workflow name' : 'Group/name'}
          value={value.id}
          autoFocus
          onChange={(e) => {
            change({ ...value, id: e.target.value });
          }}
          error={!!value.id && invalid}
          helperText={invalid ? 'Use lowercase a–z, digits, - or _ in each part.' : undefined}
        />
      )}
      {'body' in value ? (
        <Markdown
          label="Skill instructions"
          value={value.body}
          onChange={(body) => {
            change({ ...value, body });
          }}
        />
      ) : (
        <TextField
          label={kind === 'task' ? 'Task description' : 'Workflow description'}
          multiline
          value={value.description}
          onChange={(e) => {
            change({ ...value, description: e.target.value });
          }}
        />
      )}
      {'goal' in value && <TaskFields task={value} skills={skills} change={change} />}
    </S.Fields>
  );
}

function TaskFields({
  task,
  skills,
  change,
}: {
  task: Task;
  skills: string[];
  change: (task: Task) => void;
}) {
  const setExample = (example: string) => {
    change({ ...task, example });
  };
  return (
    <>
      {(['when', 'goal', 'done'] as const).map((key) => (
        <TextField
          key={key}
          label={{ when: 'When', goal: 'Instructions', done: 'Done when' }[key]}
          multiline
          minRows={2}
          value={task[key]}
          onChange={(e) => {
            change({ ...task, [key]: e.target.value });
          }}
        />
      ))}
      {!task.example.trim() && (
        <S.Hint>
          This task needs a worked example.{' '}
          <Button
            size="small"
            onClick={() => {
              setExample(exampleStub);
            }}
          >
            Insert template
          </Button>
        </S.Hint>
      )}
      <Markdown label="Worked example" value={task.example} onChange={setExample} />
      <Autocomplete
        multiple
        options={skills}
        value={task.skills}
        filterSelectedOptions
        onChange={(_, values) => {
          change({ ...task, skills: values });
        }}
        renderInput={(params) => <TextField {...params} label="Skills" />}
      />
      <FormControlLabel
        control={
          <Checkbox
            size="small"
            checked={task.delegate}
            onChange={(e) => {
              change({ ...task, delegate: e.target.checked });
            }}
          />
        }
        label="Delegate task"
      />
    </>
  );
}
