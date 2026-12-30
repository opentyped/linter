import { Button } from '@mui/material';
import { useId, useState } from 'react';

import { trimWhitespace } from '@/_components/markdown/whitespace';
import { Contracts, contracts, outputIssue, outputRows } from '@/_components/studio/contracts';
import { Fields } from '@/_components/studio/fields';
import {
  blank,
  type Catalog,
  type Document,
  type Kind,
  records,
  validId,
} from '@/_components/studio/model';
import { Sequence } from '@/_components/studio/sequence';
import { taskIssue } from '@/_components/studio/task';
import { stageIssue } from '@/_components/studio/workflow';

import type { Submit } from './model';
import * as S from './styles';

type Rows = ReturnType<typeof outputRows>;

type Draft = { value: Document; original?: Document; rows: Rows };

function initial(kind: Kind, original?: Document): Draft {
  const value = original ?? blank(kind);
  return { value, original, rows: outputRows('outputs' in value ? value.outputs : {}) };
}

function modified(draft: Draft, kind: Kind) {
  const base = initial(kind, draft.original);
  return (
    JSON.stringify(draft.value) !== JSON.stringify(base.value) ||
    JSON.stringify(draft.rows) !== JSON.stringify(base.rows)
  );
}

function issueFor({ value, original, rows }: Draft, catalog: Catalog, kind: Kind) {
  if (!validId(value.id, kind)) return 'Enter a valid ' + kind + ' ID.';
  if (value.id.length > 120) return 'Use at most 120 characters for the ID.';
  if (!original && records(catalog, kind).some((item) => item.id === value.id))
    return 'This ID is in use. Select the existing definition above to edit it.';
  if ('body' in value) return trimWhitespace(value.body) ? '' : 'Write the skill instructions.';
  if ('stages' in value) return stageIssue(value, catalog.tasks);
  return taskIssue(value) || outputIssue(rows);
}

export function useDefinitions() {
  const [kind, choose] = useState<Kind>('skill');
  const [drafts, set] = useState<Partial<Record<Kind, Draft>>>({});
  const draft = drafts[kind] ?? initial(kind);
  const changed = modified(draft, kind);
  const unsaved = Object.entries(drafts).some(([key, entry]) => modified(entry, key as Kind));

  function select(original?: Document) {
    set((all) => ({ ...all, [kind]: initial(kind, original) }));
  }

  function change(patch: Partial<Document>) {
    set((all) => {
      const current = all[kind] ?? draft;
      return { ...all, [kind]: { ...current, value: { ...current.value, ...patch } } };
    });
  }

  function update(rows: Rows) {
    set((all) => ({ ...all, [kind]: { ...(all[kind] ?? draft), rows } }));
  }

  function save(submit: Submit, catalog: Catalog, refresh: () => void) {
    const { value } = draft;
    if (!changed || issueFor(draft, catalog, kind)) return;
    if (!confirm('Save ' + value.id + '? This affects future runs only.')) return;
    const item = 'outputs' in value ? { ...value, outputs: contracts(draft.rows) } : value;
    submit({ item }, () => {
      refresh();
      select(item);
    });
  }

  return { kind, choose, draft, changed, unsaved, select, change, update, save };
}

type Props = ReturnType<typeof useDefinitions> & {
  catalog: Catalog;
  saving: boolean;
  onSave: () => void;
};

export function DefinitionFields({
  kind,
  draft,
  changed,
  select,
  change,
  update,
  catalog,
  saving,
  onSave,
}: Props) {
  const [resetVersion, reset] = useState(0);
  const { value, original } = draft;
  const hint = useId();
  const issue = issueFor(draft, catalog, kind);
  return (
    <>
      <S.Editing>
        <Fields {...{ kind, value, change, catalog, resetVersion }} existing={!!original} />
        {'outputs' in value && <Contracts rows={draft.rows} change={update} />}
        {'stages' in value && (
          <Sequence
            key={resetVersion}
            creating={!original}
            workflow={value}
            tasks={catalog.tasks}
            change={(stages) => {
              change({ stages });
            }}
          />
        )}
      </S.Editing>
      {changed && issue && (
        <small id={hint} role="status">
          {issue}
        </small>
      )}
      <S.Links>
        <Button
          disabled={!changed || saving}
          onClick={() => {
            reset((n) => n + 1);
            select(original);
          }}
        >
          Reset
        </Button>
        <Button
          disabled={saving || !changed || !!issue}
          variant="contained"
          aria-describedby={changed && issue ? hint : undefined}
          onClick={onSave}
        >
          Save definition
        </Button>
      </S.Links>
    </>
  );
}
