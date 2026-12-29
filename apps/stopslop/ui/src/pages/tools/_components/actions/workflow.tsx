import Alert from '@mui/material/Alert';
import Button from '@mui/material/Button';
import MenuItem from '@mui/material/MenuItem';
import TextField from '@mui/material/TextField';
import { useState } from 'react';

import { progress } from '@/_components/loading';
import { MarkdownPreview } from '@/_components/markdown';
import { Status } from '@/_components/status';
import { useRead } from '@/_components/studio/history';
import {
  current,
  proposalFor,
  type Run,
  runLink,
  type RunSummary,
  taskInstructions,
  workflowsLink,
} from '@/_components/studio/model';
import { EarlierNotes, useProgressNote } from '@/_components/studio/recovery';
import { ReplacementLink } from '@/_components/studio/revise';
import { marksFor, RunDocument, useAssignment } from '@/_components/studio/runs';
import { canMark } from '@/_components/studio/task';
import { getRun, listRuns } from '@/api/http';

import {
  type Controls,
  evidenceFields,
  evidenceIssue,
  reviewRunLabel,
  setupWorkflow,
  type StepProps,
  type WorkflowProps,
} from './model';
import { RunSelect, Start } from './start';
import * as S from './styles';

type WorkflowControls = WorkflowProps & Controls;

export function Workflow({ name, submit, revision, clear }: WorkflowControls) {
  const [attempt, retry] = useState(0);
  return (
    <>
      {name === 'start' ? (
        <Start {...{ submit, clear }} revision={revision + attempt} />
      ) : (
        <Picker {...{ name, submit, clear }} revision={revision + attempt} />
      )}
      <S.Links>
        <Button href={workflowsLink}>Open workflows</Button>
        <Button
          onClick={() => {
            clear();
            retry((n) => n + 1);
          }}
        >
          Refresh
        </Button>
      </S.Links>
    </>
  );
}

function setupRun({ name, status }: RunSummary) {
  return setupWorkflow(name) && ['pending', 'active', 'blocked'].includes(status);
}

function Picker(controls: WorkflowControls) {
  const { name, revision, clear } = controls;
  const list = useRead(listRuns, revision);
  const [id, select] = useState<number>();
  const applying = name === 'apply';
  const runs = list.data?.filter((row) => !applying || setupRun(row));
  const run = runs?.find((row) => row.id === id);
  const action = useRunAction(controls, run?.id);
  if (!runs) return <Status error={list.error} label={progress.runs} />;
  if (!runs.length && !id)
    return (
      <Alert severity="info">
        {applying ? 'No unfinished setup runs.' : 'No workflow runs yet.'}{' '}
        <a href="#/tools/workflow_start">Start a run</a>
      </Alert>
    );
  return (
    <>
      <RunSelect
        runs={runs}
        label={applying ? 'Setup run' : 'Run'}
        id={id}
        empty={name === 'status' ? 'Latest run' : undefined}
        select={(next) => {
          clear();
          select(next);
        }}
      />
      {(!id || run) && action}
    </>
  );
}

function useRunAction({ name, submit, clear }: WorkflowControls, id?: number) {
  const detail = useRead(getRun, name === 'status' ? undefined : id);
  const assignment = useAssignment(detail.data, clear);
  if (name === 'status')
    return (
      <Button
        variant="contained"
        onClick={() => {
          submit(id === undefined ? {} : { run: id });
        }}
      >
        View status
      </Button>
    );
  if (id === undefined) return null;
  if (!detail.data) return <Status error={detail.error} label={progress.run} />;
  return (
    <>
      <RunDocument run={detail.data} />
      <EarlierNotes run={detail.data} />
      <Update key={id} run={detail.data} {...{ name, submit }} {...assignment} />
    </>
  );
}

type UpdateProps = WorkflowProps & { run: Run } & ReturnType<typeof useAssignment>;

export function Archived({ id }: { id: number }) {
  return (
    <Alert severity="info">
      Archived · Read-only <ReplacementLink id={id} />
    </Alert>
  );
}

function Update({ run, name, submit, selected: item, picker }: UpdateProps) {
  if (run.superseded_by !== undefined) return <Archived id={run.superseded_by} />;
  if (!item)
    return <Alert severity="info">{current(run) ? 'No tasks ready' : 'Run complete'}</Alert>;
  return (
    <>
      <p>{run.request}</p>
      {picker}
      <strong>
        {item.position} · {item.stage} / {item.task.id} · {item.status}
      </strong>
      {item.note && <p>{item.note}</p>}
      <MarkdownPreview value={taskInstructions(item.task)} />
      {name === 'apply' ? (
        <Apply {...{ run, item, submit }} />
      ) : (
        <Mark key={String(item.position) + item.status} {...{ run, item, submit }} />
      )}
    </>
  );
}

function Apply({ run, item, submit }: StepProps) {
  const { text, approved } = proposalFor(run, item);
  if (item.operation !== 'apply')
    return <Alert severity="info">Select a setup run at change/specification.</Alert>;
  if (!approved)
    return <Alert severity="warning">The proposed specification needs human approval.</Alert>;
  return (
    <>
      <strong>Approved specification</strong>
      <S.Source>{text}</S.Source>
      <Button
        variant="contained"
        onClick={() => {
          submit({ run: run.id });
        }}
      >
        Apply specification and lock
      </Button>
    </>
  );
}

const labels: Record<Run['marks'][number], string> = {
  active: 'Active',
  done: 'Done',
  blocked: 'Blocked',
  skipped: 'Skipped',
};

function Mark({ run, item, submit }: StepProps) {
  const [status, set] = useState('');
  const [note, write] = useProgressNote(run, item);
  const approval = item.operation === 'approval';
  const marks = marksFor(run, item);
  const issue = evidenceIssue(item, note, status);
  return (
    <>
      {approval && (
        <Alert severity="info">
          Only a person can approve this task.{' '}
          <Button href={runLink(run.id)}>{reviewRunLabel(run.id)}</Button>
        </Alert>
      )}
      <TextField
        select
        required
        label="Status"
        value={status}
        onChange={(e) => {
          set(e.target.value);
        }}
      >
        {marks.map((value) => (
          <MenuItem key={value} value={value}>
            {labels[value]}
          </MenuItem>
        ))}
      </TextField>
      <TextField
        multiline
        minRows={3}
        label="Evidence or reason"
        required={status !== 'active'}
        value={note}
        onChange={(e) => {
          write(e.target.value);
        }}
        {...(status === 'done' && evidenceFields(run, item))}
        {...(issue && { error: true, helperText: issue })}
      />
      <Button
        variant="contained"
        disabled={!!issue || !canMark(item, status, note)}
        onClick={() => {
          submit({ run: run.id, position: item.position, status, note });
        }}
      >
        Mark progress
      </Button>
    </>
  );
}
