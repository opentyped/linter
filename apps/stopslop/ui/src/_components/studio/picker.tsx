import styled from '@emotion/styled';
import Autocomplete, { createFilterOptions } from '@mui/material/Autocomplete';
import TextField from '@mui/material/TextField';
import { type HTMLAttributes, type Key, useMemo } from 'react';

import {
  type Catalog,
  description,
  type Document,
  isTask,
  type Kind,
  part,
  records,
  type Skill,
  validId,
} from './model';
import { taskTitle } from './workflow';

export const CatalogLabel = styled.span`
  min-width: 0;
  font-size: 13px;
  line-height: 1.4;
  font-weight: 600;
  overflow-wrap: anywhere;
  && small {
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    overflow: hidden;
    white-space: normal;
    margin-top: 2px;
    font-weight: 400;
    font-size: 12px;
    color: var(--soft);
  }
`;

type CatalogItemProps = {
  label: string;
  id?: string;
  summary?: string;
};

export function CatalogItem({ label, id, summary }: CatalogItemProps) {
  return (
    <CatalogLabel>
      {label}
      {id && id !== label && <small title={id}>{id}</small>}
      {summary && <small>{summary}</small>}
    </CatalogLabel>
  );
}

const popup = {
  popper: {
    placement: 'bottom-start' as const,
    sx: {
      minWidth: 'min(360px, 96vw)',
      maxWidth: 'min(600px, 96vw)',
      '& .MuiAutocomplete-paper': { background: 'var(--surface)', color: 'var(--ink)' },
      '& .MuiAutocomplete-option.Mui-focused': { background: 'var(--selected)' },
      '& .MuiAutocomplete-option.Mui-focusVisible': {
        outline: '2px solid var(--focus)',
        outlineOffset: '-2px',
      },
    },
  },
};

type OptionProps = HTMLAttributes<HTMLLIElement> & { key: Key };

function picker(summaries: Map<string, string>, titles: Map<string, string>) {
  return {
    options: [...summaries.keys()],
    filterOptions: createFilterOptions<string>({
      trim: true,
      stringify: (id) => [titles.get(id), id, summaries.get(id)].filter(Boolean).join(' '),
    }),
    renderOption({ key, ...props }: OptionProps, id: string) {
      const summary = summaries.get(id);
      return (
        <li key={key} {...props} title={summary}>
          <CatalogItem label={titles.get(id) ?? id} id={id} summary={summary} />
        </li>
      );
    },
    slotProps: popup,
    size: 'small' as const,
  };
}

type NameProps = {
  kind: Kind;
  catalog: Catalog;
  id: string;
  change: (id: string) => void;
};

function groupPrefixes(items: Document[]) {
  return [...new Set(items.map(({ id }) => id.slice(0, id.indexOf('/') + 1)))];
}

export function DefinitionName({ kind, catalog, id, change }: NameProps) {
  const invalid = !validId(id, kind);
  const prefix = kind !== 'workflow' && id.endsWith('/') && part.test(id.slice(0, -1));
  const field = {
    autoFocus: true,
    error: !!id && invalid && !prefix,
    helperText: prefix
      ? 'Enter a name after the slash.'
      : invalid
        ? 'Use lowercase a–z, digits, - or _ in each part.'
        : undefined,
  };
  if (kind === 'workflow')
    return (
      <TextField
        {...field}
        label="Workflow name"
        value={id}
        onChange={(e) => {
          change(e.target.value);
        }}
      />
    );
  const groups = id.includes('/') ? [] : groupPrefixes(records(catalog, kind));
  return (
    <Autocomplete
      freeSolo
      size="small"
      options={groups}
      slotProps={popup}
      forcePopupIcon={groups.length > 0}
      openText="Show groups"
      value={null}
      inputValue={id}
      onInputChange={(_, text) => {
        change(text);
      }}
      renderInput={(params) => (
        <TextField
          {...params}
          {...field}
          label="Group/name"
          placeholder={groups.length ? 'Choose a group or enter a new one' : 'Enter group/name'}
        />
      )}
    />
  );
}

// Keep IDs as the controlled values. The catalog order need not match the order of a draft.
export function catalogOptions(items: Document[]) {
  const summaries = new Map(items.map((item) => [item.id, description(item)]));
  const titles = new Map(items.filter(isTask).map((task) => [task.id, taskTitle(task)]));
  return { summaries, titles, input: picker(summaries, titles) };
}

type Skills = {
  skills: Skill[];
  value: string[];
  change: (ids: string[]) => void;
};

export function SkillPicker({ skills, value, change }: Skills) {
  const choices = useMemo(() => catalogOptions(skills), [skills]);
  return (
    <Autocomplete
      {...choices.input}
      multiple
      filterSelectedOptions
      value={value}
      onChange={(_, ids) => {
        change(ids);
      }}
      noOptionsText={skills.length ? 'No more matching skills' : 'No skills available'}
      renderInput={(params) => (
        <TextField
          {...params}
          label="Skills"
          placeholder={value.length ? 'Add skill' : 'Search by ID or heading'}
        />
      )}
    />
  );
}

type Tasks = {
  choices: ReturnType<typeof catalogOptions>;
  add: (id: string) => void;
};

export function TaskPicker({ choices, add }: Tasks) {
  return (
    <Autocomplete
      {...choices.input}
      value={null}
      blurOnSelect
      onChange={(_, id) => {
        if (id) add(id);
      }}
      noOptionsText={choices.summaries.size ? 'No matching tasks' : 'No eligible tasks'}
      renderInput={(params) => (
        <TextField {...params} label="Add task" placeholder="Search by title, ID or description" />
      )}
    />
  );
}
