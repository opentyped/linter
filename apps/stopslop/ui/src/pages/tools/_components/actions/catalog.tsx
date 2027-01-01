import { Autocomplete, Button, MenuItem, TextField } from '@mui/material';
import { useMemo, useState } from 'react';

import { progress } from '@/_components/loading';
import { Status } from '@/_components/status';
import { useRead } from '@/_components/studio/history';
import {
  type Catalog,
  catalogPlaceholder,
  catalogSearch,
  catalogSearchArgs,
  type Kind,
  readCatalog,
  records,
  type SkillTag,
  workflowsLink,
} from '@/_components/studio/model';
import { catalogOptions } from '@/_components/studio/picker';
import { TagFilter } from '@/_components/studio/search';
import { draftGuard } from '@/route';

import { DefinitionFields, useDefinitions } from './definition';
import { SearchForm } from './forms';
import type { Controls } from './model';
import { usePicker } from './picker';
import * as S from './styles';

const kinds = { skill: 'Skills', task: 'Tasks', workflow: 'Workflows' };

type Filter = Kind | '';

function Type({
  value,
  choose,
  all,
}: {
  value: Filter;
  choose: (kind: Filter) => void;
  all?: boolean;
}) {
  return (
    <TextField
      label="Definition type"
      select
      slotProps={{ inputLabel: { shrink: true }, select: { displayEmpty: true } }}
      value={value}
      onChange={(event) => {
        const next = event.target.value;
        if (next === '' || next === 'skill' || next === 'task' || next === 'workflow') choose(next);
      }}
    >
      {all && <MenuItem value="">All definitions</MenuItem>}
      {Object.entries(kinds).map(([kind, label]) => (
        <MenuItem key={kind} value={kind}>
          {label}
        </MenuItem>
      ))}
    </TextField>
  );
}

function Editors() {
  return (
    <S.Links>
      <Button href="#/skills">Skills</Button>
      <Button href="#/tasks">Tasks</Button>
      <Button href={workflowsLink}>Workflows</Button>
    </S.Links>
  );
}

export function CatalogSearch({ submit, clear }: Controls) {
  const [kind, choose] = useState<Filter>('');
  const [tag, setTag] = useState<SkillTag | ''>('');
  return (
    <SearchForm
      name={catalogSearch}
      clear={clear}
      queryOptional={!!tag}
      onSearch={(query) => {
        submit(catalogSearchArgs(kind, query, tag));
      }}
    >
      <Type
        all
        value={kind}
        choose={(next) => {
          clear();
          if (next && next !== 'skill') setTag('');
          choose(next);
        }}
      />
      {(!kind || kind === 'skill') && (
        <TagFilter
          label="Skill tag"
          tag={tag}
          filter={(value) => {
            clear();
            setTag(value);
          }}
        />
      )}
    </SearchForm>
  );
}

type Selection = {
  catalog: Catalog;
  kind: Kind;
  id?: string;
  select: (id?: string) => void;
  editing?: boolean;
};

function Choose({ catalog, kind, id, select, editing }: Selection) {
  const choices = useMemo(() => catalogOptions(records(catalog, kind)), [catalog, kind]);
  const picker = usePicker<string>(id ?? '', (next) => {
    select(next ?? undefined);
  });
  return (
    <Autocomplete
      {...choices.input}
      {...picker}
      value={id ?? null}
      noOptionsText={
        choices.summaries.size ? 'No matching definitions' : 'No definitions of this type'
      }
      renderInput={(params) => (
        <TextField
          {...params}
          label={editing ? 'Edit existing ' + kind : 'Choose a ' + kind}
          placeholder={catalogPlaceholder}
          helperText={
            editing
              ? id
                ? 'Clear to create a new definition.'
                : 'Leave empty to create a new ' + kind + '.'
              : 'Leave empty to list all ' + kinds[kind].toLowerCase() + '.'
          }
        />
      )}
    />
  );
}

export function Lookup({ submit, clear }: Controls) {
  const [kind, choose] = useState<Filter>('');
  const [id, select] = useState<string>();
  const [attempt, retry] = useState(0);
  const catalog = useRead(readCatalog, kind ? attempt : undefined);
  return (
    <>
      <Type
        all
        value={kind}
        choose={(next) => {
          clear();
          choose(next);
          select(undefined);
        }}
      />
      {kind &&
        (catalog.data ? (
          <Choose
            key={kind}
            catalog={catalog.data}
            {...{ kind, id }}
            select={(next) => {
              clear();
              select(next);
            }}
          />
        ) : (
          <Status
            label={progress.catalog}
            error={catalog.error}
            retry={() => {
              retry((n) => n + 1);
            }}
          />
        ))}
      <Button
        variant="contained"
        onClick={() => {
          submit(kind ? { kind, id } : {});
        }}
      >
        {id ? 'Read definition' : 'List definitions'}
      </Button>
      <Editors />
    </>
  );
}

export function Definition({ submit, clear, saving }: Controls & { saving: boolean }) {
  const [attempt, retry] = useState(0);
  const catalog = useRead(readCatalog, attempt);
  const state = useDefinitions();
  const { kind, draft, unsaved, select, choose, save } = state;
  if (!catalog.data)
    return (
      <>
        <draftGuard.UnsavedChanges dirty={unsaved} saving={saving} />
        <Status
          label={progress.catalog}
          error={catalog.error}
          retry={() => {
            retry((n) => n + 1);
          }}
        />
      </>
    );
  const items = catalog.data;
  return (
    <>
      <draftGuard.UnsavedChanges dirty={unsaved} saving={saving} />
      <Type
        value={kind}
        choose={(next) => {
          if (!next) return;
          clear();
          choose(next);
        }}
      />
      <Choose
        key={kind}
        editing
        catalog={items}
        kind={kind}
        id={draft.original?.id}
        select={(id) => {
          if (!draftGuard.canLeave(state.changed)) return;
          clear();
          select(records(items, kind).find((doc) => doc.id === id));
        }}
      />
      <DefinitionFields
        key={kind + '/' + (draft.original?.id ?? '')}
        catalog={items}
        {...state}
        saving={saving}
        onSave={() => {
          save(submit, items, () => {
            retry((n) => n + 1);
          });
        }}
      />
      <Editors />
    </>
  );
}
