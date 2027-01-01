import styled from '@emotion/styled';
import Autocomplete, { createFilterOptions } from '@mui/material/Autocomplete';
import Button from '@mui/material/Button';
import TextField from '@mui/material/TextField';
import { type HTMLAttributes, type Key, useMemo, useRef } from 'react';

import { progress } from '../loading';
import {
  type Catalog,
  description,
  type Document,
  isTask,
  type Kind,
  matchSummary,
  part,
  records,
  type Skill,
  skillTags,
  validId,
} from './model';
import { TagFilter, useCatalogSearch } from './search';
import * as S from './styles';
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
  detail?: string;
  summary?: string;
  tags?: string[];
};

export function CatalogItem({ label, id, detail, summary, tags }: CatalogItemProps) {
  const info = [id !== label && id, detail].filter(Boolean).join(' · ');
  return (
    <CatalogLabel>
      {label}
      {info && <small title={id}>{info}</small>}
      {summary && <small>{summary}</small>}
      {!!tags?.length && <small title={tags.join(', ')}>#{tags.join(' #')}</small>}
    </CatalogLabel>
  );
}

const popup = {
  popper: {
    placement: 'bottom-start' as const,
    sx: {
      minWidth: 'min(360px, 96vw)',
      maxWidth: 'min(600px, 96vw)',
    },
  },
};

type OptionProps = HTMLAttributes<HTMLLIElement> & { key: Key };

function picker(
  summaries: Map<string, string>,
  titles: Map<string, string>,
  tags: Map<string, string[]>,
) {
  return {
    options: [...summaries.keys()],
    filterOptions: createFilterOptions<string>({
      trim: true,
      stringify: (id) =>
        [titles.get(id), id, summaries.get(id), tags.get(id)?.join(' ')].filter(Boolean).join(' '),
    }),
    renderOption({ key, ...props }: OptionProps, id: string) {
      const summary = summaries.get(id);
      return (
        <li key={key} {...props} title={summary}>
          <CatalogItem label={titles.get(id) ?? id} id={id} summary={summary} tags={tags.get(id)} />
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

export function catalogTitle(item: Document) {
  if (isTask(item)) return taskTitle(item);
  if ('body' in item) {
    const title = item.title?.trim();
    if (title) return title;
  }
}

// Keep IDs as the controlled values. The catalog order need not match the order of a draft.
export function catalogOptions(items: Document[]) {
  const summaries = new Map(items.map((item) => [item.id, description(item)]));
  const titles = new Map<string, string>();
  const tags = new Map<string, string[]>();
  for (const item of items) {
    const title = catalogTitle(item);
    if (title) titles.set(item.id, title);
    if ('body' in item) tags.set(item.id, skillTags(item));
  }
  return { summaries, titles, input: picker(summaries, titles, tags) };
}

type Skills = {
  skills: Skill[];
  value: string[];
  change: (ids: string[]) => void;
};

export function SkillPicker({ skills, value, change }: Skills) {
  const input = useRef<HTMLInputElement>(null);
  const search = useCatalogSearch('skill', skills);
  const { available, tag, filter, results, pending, error } = search;
  const choices = useMemo(() => catalogOptions(available).input, [available]);
  const matches = results?.matches.filter(({ id }) => !value.includes(id));

  function byIntent() {
    search.submit();
    input.current?.focus();
  }

  return (
    <S.SkillSearch>
      <TagFilter {...{ tag, filter }} />
      <S.Actions>
        <Autocomplete
          {...choices}
          multiple
          filterSelectedOptions
          clearOnBlur={false}
          clearText={search.text ? 'Clear search' : 'Clear selected skills'}
          openOnFocus
          value={value}
          inputValue={search.text}
          onInputChange={(_, text) => {
            search.change(text);
          }}
          options={pending ? [] : (matches?.map(({ id }) => id) ?? choices.options)}
          filterOptions={matches ? (options) => options : choices.filterOptions}
          loading={pending}
          loadingText={progress.catalogSearch}
          onChange={(_, ids, reason) => {
            // MUI also clears all selected IDs when clearing the search text.
            if (reason !== 'clear' || !search.text) change(ids);
          }}
          onKeyDown={(event) => {
            if (
              event.key === 'Enter' &&
              !event.nativeEvent.isComposing &&
              !input.current?.getAttribute('aria-activedescendant')
            )
              byIntent();
          }}
          noOptionsText={skills.length ? 'No more matching skills' : 'No skills available'}
          renderInput={(params) => (
            <TextField
              {...params}
              inputRef={input}
              label="Skills"
              placeholder={value.length ? 'Add skill' : 'Search by title, ID or description'}
              helperText={error ?? (matches && results && matchSummary({ ...results, matches }))}
              error={!!error}
            />
          )}
        />
        <Button
          aria-label="Search skills by intent"
          title="Search skills by intent (Enter)"
          disabled={!search.query || pending}
          onClick={byIntent}
        >
          By intent
        </Button>
      </S.Actions>
    </S.SkillSearch>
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
