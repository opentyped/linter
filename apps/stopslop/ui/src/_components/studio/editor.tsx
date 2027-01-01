import { Button } from '@mui/material';
import { useId, useLayoutEffect, useMemo, useState } from 'react';

import { Comparison } from './comparison';
import { Contracts, contracts, outputIssue, outputRows } from './contracts';
import { DialogButton } from './dialog-button';
import { type FieldPatch, Fields } from './fields';
import {
  blank,
  type Catalog,
  type Document,
  isTask,
  type Kind,
  nameLimit,
  originLabel,
  originOf,
  records,
  type Stage,
  validId,
} from './model';
import { catalogTitle } from './picker';
import { Sequence } from './sequence';
import * as S from './styles';
import { taskIssue } from './task';
import { readableName, stageIssue } from './workflow';

type Props = {
  catalog: Catalog;
  kind: Kind;
  original?: Document;
  group: string;
  save: (value: Document) => void;
  remove: () => void;
  dirty: (changed: boolean) => void;
};

function validate({ kind, original, catalog }: Props, value: Document) {
  if (value.id.length > nameLimit) return `Use at most ${nameLimit} characters for the ID.`;
  if (!validId(value.id, kind)) return 'Enter a valid name.';
  if (!original && records(catalog, kind).some((item) => item.id === value.id))
    return 'Name already in use.';
  if (isTask(value)) return taskIssue(value);
  if ('stages' in value) return stageIssue(value, catalog.tasks);
  return value.body.trim() ? '' : 'Add skill instructions.';
}

function useDraft({ original, kind, group, dirty }: Props) {
  const [base] = useState(() => original ?? blank(kind, group));
  const [value, set] = useState(base);
  const initial = useMemo(() => outputRows(isTask(base) ? base.outputs : {}), [base]);
  const [rows, update] = useState(initial);
  const [resetVersion, bump] = useState(0);
  const changed =
    JSON.stringify(value) !== JSON.stringify(base) ||
    JSON.stringify(rows) !== JSON.stringify(initial);
  useLayoutEffect(() => {
    dirty(changed);
  }, [dirty, changed]);

  return {
    value,
    rows,
    update,
    changed,
    resetVersion,
    document: isTask(value) ? { ...value, outputs: contracts(rows) } : value,
    reset: () => {
      set(base);
      update(initial);
      bump(resetVersion + 1);
    },
    change: (patch: FieldPatch) => {
      set((current) => ({ ...current, ...patch }));
    },
  };
}

type Draft = ReturnType<typeof useDraft>;

const explanation = {
  builtin: 'Bundled with Stopslop. Saving creates a full project override in .stopslop/.',
  override: 'Replaces the entire built-in definition for this project. Reset removes the override.',
  project: 'Available only in this project under .stopslop/.',
};

function heading(original: Document) {
  if ('stages' in original) return readableName(original.id);
  return catalogTitle(original) ?? original.id;
}

type HeaderProps = { props: Props; draft: Draft; issue: string };

function Header({ props, draft, issue }: HeaderProps) {
  const { original, catalog, kind } = props;
  const hint = useId();
  const origin = original && originOf(catalog, kind, original.id);
  const title = original && heading(original);
  return (
    <>
      <S.Bar data-kind={kind}>
        <S.Actions>
          <h2 title={original?.id}>{title ?? 'New ' + kind}</h2>
          {original && kind !== 'workflow' && title !== original.id && (
            <S.Counts>{original.id}</S.Counts>
          )}
          {'stages' in draft.value && (
            <>
              {origin && <S.Origin title={explanation[origin]}>{originLabel[origin]}</S.Origin>}
              <WorkflowSize stages={draft.value.stages} />
            </>
          )}
        </S.Actions>
        <DraftActions {...{ props, draft, issue, origin, hint }} />
      </S.Bar>
      {origin && kind !== 'workflow' && (
        <S.Hint>
          <strong>{originLabel[origin]}</strong> · {explanation[origin]}
        </S.Hint>
      )}
      <S.Hint id={hint} aria-live="polite">
        {issue}
      </S.Hint>
    </>
  );
}

function DraftActions({
  props,
  draft,
  issue,
  origin,
  hint,
}: HeaderProps & { origin?: keyof typeof originLabel; hint: string }) {
  const { kind, original, remove, save } = props;
  const { changed, reset, document } = draft;
  const showSave = kind !== 'workflow' || !original || changed || !!issue;
  return (
    <S.Actions>
      <OriginActions {...{ origin, draft, remove, kind }} />
      {changed && <Button onClick={reset}>Discard edits</Button>}
      {showSave && (
        <Button
          variant="contained"
          aria-describedby={issue ? hint : undefined}
          disabled={!changed || !!issue}
          onClick={() => {
            save(document);
          }}
        >
          {origin === 'builtin' ? 'Save override' : 'Save ' + kind}
        </Button>
      )}
    </S.Actions>
  );
}

function WorkflowSize({ stages }: { stages: Stage[] }) {
  const groups = stages.flatMap((s) => s.groups);
  const tasks = groups.reduce((sum, g) => sum + g.tasks.length, 0);
  return (
    <S.Counts>
      {stages.length} {stages.length === 1 ? 'stage' : 'stages'} · {groups.length}{' '}
      {groups.length === 1 ? 'group' : 'groups'} · {tasks} {tasks === 1 ? 'task' : 'tasks'}
    </S.Counts>
  );
}

export function Editor(props: Props) {
  const { catalog, kind, original } = props;
  const draft = useDraft(props);
  const { value, change, resetVersion, rows, update } = draft;
  const issue = validate(props, value) || (isTask(value) ? outputIssue(rows) : '');
  const Container = 'stages' in value ? 'div' : S.Scroll;
  return (
    <S.Editor aria-label={kind === 'workflow' ? 'Workflow diagram' : undefined}>
      <Header {...{ props, draft, issue }} />
      <Container key={`fields-${resetVersion}`}>
        <Fields {...{ kind, value, change, catalog, resetVersion }} existing={!!original} />
        {isTask(value) && (
          <S.Fields data-kind="task">
            <Contracts rows={rows} change={update} />
          </S.Fields>
        )}
      </Container>
      {'stages' in value && (
        <Sequence
          key={resetVersion}
          workflow={value}
          tasks={catalog.tasks}
          creating={!original}
          change={(stages) => {
            change({ stages });
          }}
        />
      )}
    </S.Editor>
  );
}

function OriginActions({
  origin,
  draft,
  remove,
  kind,
}: {
  origin?: keyof typeof originLabel;
  draft: Draft;
  remove: () => void;
  kind: Kind;
}) {
  const { changed, document } = draft;
  const override = origin === 'override';
  const action = override ? 'Reset to built-in' : 'Delete';
  return (
    <>
      {(override || (origin === 'builtin' && changed)) && (
        <DialogButton
          label="Compare with built-in"
          disabled={isTask(document) && !!outputIssue(draft.rows)}
        >
          {(close) => (
            <Comparison
              kind={kind}
              id={document.id}
              draft={changed ? document : undefined}
              close={close}
            />
          )}
        </DialogButton>
      )}
      {(origin === 'project' || override) && (
        <Button
          color="error"
          onClick={() => {
            if (
              confirm(
                override
                  ? 'Remove the full project override and restore the built-in definition?'
                  : 'Delete ' + document.id + '?',
              )
            )
              remove();
          }}
        >
          {action}
        </Button>
      )}
    </>
  );
}
