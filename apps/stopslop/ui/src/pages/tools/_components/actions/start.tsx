import { Alert, Button, MenuItem, TextField } from '@mui/material';
import { useContext, useState } from 'react';

import { progress } from '@/_components/loading';
import { trimWhitespace } from '@/_components/markdown/whitespace';
import { Status } from '@/_components/status';
import { useRead } from '@/_components/studio/history';
import {
  current,
  readCatalog,
  type Run,
  runLink,
  type RunSummary,
  type Workflow,
} from '@/_components/studio/model';
import { CatalogLabel } from '@/_components/studio/picker';
import { Drafts, useRunRequest } from '@/_components/studio/recovery';
import { getRun, listRuns } from '@/api/http';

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
  const item = current(run);
  return (
    run.name === name && run.superseded_by === undefined && (!item || item.status === 'blocked')
  );
}

function useRevision(name: string, revision: number, clear: () => void) {
  const [id, select] = useState<number>();
  const list = useRead(listRuns, name ? revision : undefined);
  const runs = list.data?.filter(
    (row) => row.name === name && (row.status === 'complete' || row.status === 'blocked'),
  );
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
            ? `${current(run) ? 'will be archived' : 'stays complete'}. The new run uses ${run.mode} mode. No prior decisions or approvals carry over.`
            : 'cannot be revised. Refresh the list or choose another run.'}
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

function requestIssue(request: string) {
  if (request && !trimWhitespace(request)) return 'Describe your request.';
}

// A run can be replaced while its draft is hidden. Keep the text reachable
// even after the run disappears from the list of eligible revisions.
function OtherRequests({
  active,
  open,
}: {
  active: string;
  open: (workflow: string, previous?: number) => void;
}) {
  const drafts = useContext(Drafts)?.requests.filter(
    ({ name, request }) => request && name !== active,
  );
  if (!drafts?.length) return null;
  return (
    <S.Links role="group" aria-label="Other request drafts">
      <small>Other drafts</small>
      {drafts.map(({ name }) => {
        const [workflow = '', previous] = name.split('/');
        return (
          <Button
            size="small"
            key={name}
            onClick={() => {
              open(workflow, Number(previous) || undefined);
            }}
          >
            {workflow}
            {previous && ' · Run #' + previous}
          </Button>
        );
      })}
    </S.Links>
  );
}

export function Start({ revision, submit, clear }: Controls) {
  const catalog = useRead(readCatalog, revision);
  const [name, select] = useState('');
  const prior = useRevision(name, revision, clear);
  // A slash cannot occur in a workflow name. Keep each revision's request separate.
  const key = prior.id ? `${name}/${prior.id}` : name;
  const draft = useRunRequest(key);
  const { request, setRequest } = draft;
  const mode = prior.run?.mode ?? draft.mode;
  if (!catalog.data) return <Status error={catalog.error} label="Loading workflows…" />;
  const { workflows } = catalog.data;
  const workflow = workflows.find((item) => item.id === name);
  const issue = requestIssue(request);
  const valid = workflow && prior.ready && request && !issue;

  function start() {
    if (!valid) return;
    submit({ name, request, mode, previous_run: prior.id }, () => {
      setRequest?.(key);
      prior.select(undefined);
    });
  }

  return (
    <>
      <WorkflowSelect
        {...{ name, workflows, workflow }}
        change={(next) => {
          clear();
          if (!name) {
            setRequest?.(next, request, mode);
            setRequest?.('');
          }
          prior.select(undefined);
          select(next);
        }}
      />
      {name && <Previous {...prior} />}
      {!prior.id && (
        <Mode name={name} mode={mode} change={(next) => setRequest?.(key, request, next)} />
      )}
      <TextField
        required
        label={prior.id ? 'New requirements' : 'Request and constraints'}
        error={!!issue}
        helperText={issue}
        multiline
        minRows={3}
        value={request}
        onChange={(event) => {
          setRequest?.(key, event.target.value, mode);
        }}
      />
      <Button variant="contained" disabled={!valid} onClick={start}>
        {prior.id ? 'Start revision' : 'Start run'}
      </Button>
      <OtherRequests
        active={key}
        open={(workflow, previous) => {
          select(workflow);
          prior.choose(previous);
        }}
      />
    </>
  );
}
