import { Alert, Button, MenuItem, TextField } from '@mui/material';
import { useState } from 'react';

import { progress } from '@/_components/loading';
import { Status, unassigned } from '@/_components/status';
import { useRead } from '@/_components/studio/history';
import {
  readCatalog,
  type Run,
  runLink,
  type RunSummary,
  type Workflow,
} from '@/_components/studio/model';
import { CatalogLabel } from '@/_components/studio/picker';
import { getRun, listRuns, type Schema } from '@/api/http';
import { draftGuard } from '@/route';

import type { Controls } from './model';
import * as S from './styles';

type RunProps = {
  runs: RunSummary[];
  id?: number;
  select: (id?: number) => void;
  label?: string;
  empty?: string;
};

export function RunSelect({ runs, id, select, label = 'Run', empty = 'Choose a run' }: RunProps) {
  const missing = id !== undefined && !runs.some((row) => row.id === id);
  return (
    <>
      <TextField
        select
        label={label}
        slotProps={{ inputLabel: { shrink: true }, select: { displayEmpty: true } }}
        value={id === undefined ? '' : String(id)}
        onChange={(event) => {
          select(Number(event.target.value) || undefined);
        }}
      >
        <MenuItem value="">{empty}</MenuItem>
        {missing && (
          <MenuItem disabled value={String(id)}>
            #{id} · unavailable
          </MenuItem>
        )}
        {runs.map((row) => (
          <MenuItem key={row.id} value={String(row.id)}>
            #{row.id} · {row.name} · {row.status}
          </MenuItem>
        ))}
      </TextField>
      {missing && (
        <Alert severity="warning">Run #{id} is unavailable. Choose another run or refresh.</Alert>
      )}
    </>
  );
}

function revisable(run: Run, name: string) {
  return (
    run.name === name &&
    (run.status !== 'active' ||
      run.stages.some(
        (stage) =>
          stage.status === 'active' && stage.assignments.some((item) => item.status === 'blocked'),
      ))
  );
}

function useRevision(name: string, revision: number, clear: () => void) {
  const [id, select] = useState<number>();
  const list = useRead(listRuns, name ? revision : undefined);
  const runs = list.data?.filter((row) => row.name === name);
  const eligible = runs?.some((row) => row.id === id);
  const detail = useRead(getRun, eligible ? id : undefined, revision);
  const run = detail.data;
  const ready = !id || (!!run && revisable(run, name));

  function choose(next?: number) {
    clear();
    select(next);
  }

  return {
    id,
    run,
    ready,
    runs,
    eligible,
    choose,
    select,
    listError: list.error,
    error: detail.error,
  };
}

function Previous({
  id,
  runs,
  choose,
  run,
  eligible,
  listError,
  ready,
  error,
}: ReturnType<typeof useRevision>) {
  if (!runs) return <Status label={progress.runs} error={listError} />;
  if (!runs.length && !id) return null;
  return (
    <>
      <RunSelect
        {...{ id, runs }}
        select={choose}
        label="Previous run"
        empty="None · start fresh"
      />
      {eligible && !run && <Status label={progress.run} error={error} />}
      {run && (
        <Alert severity={ready ? 'info' : 'warning'}>
          <a href={runLink(run.id)}>Run #{run.id}</a>{' '}
          {ready
            ? `stays in history. A new ${run.mode} run supersedes pending work. No decisions or approvals carry over.`
            : 'must finish or have a blocked assignment before you can revise it.'}
        </Alert>
      )}
    </>
  );
}

type Choice = {
  workflows: Workflow[];
  workflow?: Workflow;
  name: string;
  change: (name: string) => void;
};

function WorkflowSelect({ name, workflows, workflow, change }: Choice) {
  return (
    <>
      <TextField
        label="Workflow"
        required
        select
        value={name}
        slotProps={{ select: { renderValue: () => name } }}
        helperText={workflow?.description}
        onChange={(event) => {
          change(event.target.value);
        }}
      >
        {!!name && !workflow && (
          <MenuItem disabled value={name}>
            {name} · unavailable
          </MenuItem>
        )}
        {workflows.map((w) => (
          <MenuItem key={w.id} value={w.id} sx={{ maxWidth: 'min(520px, 94vw)' }}>
            <CatalogLabel>
              {w.id}
              <small>{w.description}</small>
            </CatalogLabel>
          </MenuItem>
        ))}
      </TextField>
      {!workflows.length && <Alert severity="info">Create a workflow to start a run.</Alert>}
      {name && !workflow && <Alert severity="warning">This workflow is unavailable.</Alert>}
    </>
  );
}

type ModeProps = { name: string; mode: string; change: (mode: string) => void };

function Mode({ name, mode, change }: ModeProps) {
  return (
    <TextField
      label="Mode"
      select
      value={mode}
      onChange={(event) => {
        change(event.target.value);
      }}
    >
      <MenuItem value="full">Full</MenuItem>
      <MenuItem value="plan">Plan · read only</MenuItem>
      {name === 'refactor' && <MenuItem value="review">Review · assessment only</MenuItem>}
    </TextField>
  );
}

type RequestDraft = { request: string; mode: string };

type Drafts = Record<string, RequestDraft>;

const emptyDraft = { request: '', mode: 'full' };

function OtherRequests({
  active,
  drafts,
  open,
}: {
  active: string;
  drafts: Drafts;
  open: (workflow: string, previous?: number) => void;
}) {
  const others = Object.keys(drafts).filter((key) => key !== active && drafts[key]?.request);
  if (!others.length) return null;
  return (
    <S.Links role="group" aria-label="Other request drafts">
      <small>Other drafts</small>
      {others.map((key) => {
        const [workflow = '', previous] = key.split('/');
        return (
          <Button
            size="small"
            key={key}
            onClick={() => {
              open(workflow, Number(previous) || undefined);
            }}
          >
            {workflow || unassigned}
            {previous && ' · Run #' + previous}
          </Button>
        );
      })}
    </S.Links>
  );
}

function useStart({ revision, submit, clear }: Controls) {
  const catalog = useRead(readCatalog, revision);
  const [name, select] = useState('');
  const prior = useRevision(name, revision, clear);
  const key = prior.id ? `${name}/${prior.id}` : name;
  const [drafts, set] = useState<Drafts>({});
  const { request, mode: chosen } = drafts[key] ?? emptyDraft;
  const mode = prior.run?.mode ?? chosen;
  const workflows = catalog.data?.workflows;
  const workflow = workflows?.find((item) => item.id === name);
  const dirty = Object.values(drafts).some((draft) => !!draft.request);
  const unchanged = request === prior.run?.request;
  const valid = workflow && prior.ready && request.trim() && !unchanged;

  function edit(request: string, mode: string) {
    clear();
    set({ ...drafts, [key]: { request, mode } });
  }

  function start() {
    if (!valid) return;
    submit({ name, request, mode, previous_run: prior.id } satisfies Schema['Start'], () => {
      set({ ...drafts, [key]: emptyDraft });
      prior.select(undefined);
    });
  }

  function change(next: string) {
    clear();
    if (!name && request && !drafts[next]?.request) {
      set({ ...drafts, [next]: { request, mode }, '': emptyDraft });
    }
    prior.select(undefined);
    select(next);
  }

  function open(workflow: string, previous?: number) {
    select(workflow);
    prior.choose(previous);
  }

  return {
    choice: workflows && { name, workflows, workflow, change },
    error: catalog.error,
    other: { active: key, drafts, open },
    prior,
    name,
    dirty,
    valid,
    start,
    draft: { request, mode, unchanged, edit },
  };
}

export function Start(props: Controls & { busy: boolean }) {
  const { choice, error, other, prior, name, dirty, valid, start, draft } = useStart(props);
  const { request, mode, unchanged, edit } = draft;
  return (
    <>
      <draftGuard.UnsavedChanges dirty={dirty} saving={props.busy} />
      {choice ? (
        <WorkflowSelect {...choice} />
      ) : (
        <Status error={error} label="Loading workflows…" />
      )}
      {name && <Previous {...prior} />}
      {!prior.id && (
        <Mode
          name={name}
          mode={mode}
          change={(next) => {
            edit(request, next);
          }}
        />
      )}
      <TextField
        required
        label={prior.id ? 'New requirements' : 'Request and constraints'}
        helperText={request && unchanged ? 'Change the previous requirements.' : undefined}
        multiline
        minRows={3}
        value={request}
        onChange={(event) => {
          edit(event.target.value, mode);
        }}
      />
      <Button variant="contained" disabled={!valid} onClick={start}>
        {prior.id ? 'Start revision' : 'Start run'}
      </Button>
      <OtherRequests {...other} />
    </>
  );
}
