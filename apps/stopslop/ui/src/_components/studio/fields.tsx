import { Autocomplete, FormControlLabel, Switch, TextField } from '@mui/material';
import { useId } from 'react';

import { Markdown } from '@/_components/markdown';

import {
  type Catalog,
  type Document,
  isTask,
  type Kind,
  type Skill,
  skillDomains,
  skillTags,
} from './model';
import { DefinitionName, SkillPicker } from './picker';
import * as S from './styles';
import { sectionText, taskSections } from './task';
import { taskTitle } from './workflow';

export type FieldPatch = Partial<Document> & { description?: string };

type FieldsProps = {
  kind: Kind;
  value: Document;
  existing: boolean;
  change: (patch: FieldPatch) => void;
  catalog: Catalog;
  resetVersion: number;
};

function SkillFields({ value, change }: { value: Skill; change: FieldsProps['change'] }) {
  const hint = useId();
  const tags = skillTags(value);
  return (
    <>
      <TextField
        size="small"
        label="Skill description"
        placeholder="When should someone use this skill?"
        multiline
        maxRows={2}
        value={value.description ?? ''}
        onChange={(e) => {
          const description = e.target.value;
          change({ description: description.trim() ? description : undefined });
        }}
      />
      <Autocomplete
        size="small"
        multiple
        filterSelectedOptions
        options={skillDomains}
        value={tags}
        noOptionsText="Choose an existing domain"
        onChange={(_, next) => {
          change({ tags: next.length ? next : undefined });
        }}
        renderInput={(params) => (
          <TextField
            {...params}
            label="Skill tags"
            placeholder={tags.length ? '' : 'Choose domains'}
          />
        )}
      />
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
          Include this skill in new runs for agents with project access. Blind and report groups
          receive only their assigned skills.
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
      {!('stages' in value) && (
        <TextField
          size="small"
          label={isTask(value) ? 'Task title' : 'Skill title'}
          value={value.title ?? ''}
          placeholder={isTask(value) ? taskTitle(value) : undefined}
          onChange={(e) => {
            const title = e.target.value;
            change({ title: title.trim() ? title : undefined });
          }}
        />
      )}
      {'body' in value ? (
        <SkillFields key={resetVersion} value={value} change={change} />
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
