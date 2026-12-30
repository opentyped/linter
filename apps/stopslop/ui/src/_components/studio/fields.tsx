import { FormControlLabel, Switch, TextField } from '@mui/material';
import { useId } from 'react';

import { Markdown } from '@/_components/markdown';

import { type Catalog, type Document, isTask, type Kind, type Skill } from './model';
import { DefinitionName, SkillPicker } from './picker';
import * as S from './styles';
import { sectionText, taskSections } from './task';
import { taskTitle } from './workflow';

type FieldsProps = {
  kind: Kind;
  value: Document;
  existing: boolean;
  change: (patch: Partial<Document>) => void;
  catalog: Catalog;
  resetVersion: number;
};

function SkillFields({ value, change }: { value: Skill; change: FieldsProps['change'] }) {
  const hint = useId();
  return (
    <>
      <S.SkillPreload>
        <FormControlLabel
          label="Preload"
          control={
            <Switch
              size="small"
              checked={value.preload ?? false}
              slotProps={{ input: { 'aria-describedby': hint } }}
              onChange={(_, checked) => {
                change({ preload: checked || undefined });
              }}
            />
          }
        />
        <small id={hint}>
          For project sessions and workflow assignments with project access. Never automatic for
          blind designers.
        </small>
      </S.SkillPreload>
      <Markdown
        label="Skill instructions"
        value={value.body}
        onChange={(body) => {
          change({ body });
        }}
      />
    </>
  );
}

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
      {isTask(value) && (
        <TextField
          size="small"
          label="Task title"
          value={value.title ?? ''}
          placeholder={taskTitle(value)}
          onChange={(e) => {
            const title = e.target.value;
            change({ title: title.trim() ? title : undefined });
          }}
        />
      )}
      {'body' in value ? (
        <SkillFields value={value} change={change} />
      ) : (
        <TextField
          variant={existing && kind === 'workflow' ? 'standard' : 'outlined'}
          label={kind === 'task' ? 'Task description' : 'Workflow description'}
          required
          multiline
          maxRows={2}
          value={value.description}
          onChange={(e) => {
            change({ description: e.target.value });
          }}
        />
      )}
      {isTask(value) && (
        <>
          <SkillPicker
            skills={catalog.skills}
            value={value.skills}
            change={(skills) => {
              change({ skills });
            }}
          />
          <Markdown
            label="Task details"
            reset={resetVersion}
            sections={taskSections.map(({ key, ...section }) => ({
              ...section,
              value: sectionText(value, key),
              onChange: (text) => {
                change({ [key]: text });
              },
            }))}
          />
        </>
      )}
    </S.Fields>
  );
}
