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
  readCatalog,
  type Run,
  runLink,
  taskInstructions,
  workflowsLink,
} from '@/_components/studio/model';
import { EarlierNotes, useProgressNote, useRunRequest } from '@/_components/studio/recovery';
import { getRun, listRuns } from '@/api/http';

import type { Controls, StepProps, WorkflowProps } from './model';
import * as S from './styles';

type WorkflowControls = WorkflowProps & Controls;

export function Workflow({ name, submit, revision, clear }: WorkflowControls) {
  const [attempt, retry] = useState(0);
  return (
    <>
      {name === 'start' ? (
        <Start {...{ submit, clear }} revision={attempt} />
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

function Picker({ name, submit, revision, clear }: WorkflowControls) {
  const list = useRead(listRuns, revision);
  const [selected, choose] = useState('');
  const runs = list.data ?? [];
  const run = runs.find((r) => String(r.id) === selected);
  const missing = selected !== '' && !run;
  if (!list.data) return <Status error={list.error} label={progress.runs} />;
  return (
    <>
      <TextField
        select
        label={name === 'status' && !selected ? 'Latest run' : 'Run'}
        value={selected}
        onChange={(e) => {
          clear();
          choose(e.target.value);
        }}
      >
        <MenuItem value="">{name === 'status' ? 'Latest run' : 'Choose a run'}</MenuItem>
        {missing && (
          <MenuItem disabled value={selected}>
            #{selected} · unavailable
          </MenuItem>
        )}
        {runs.map((r) => (
          <MenuItem key={r.id} value={String(r.id)}>
            #{r.id} · {r.name} · {r.status}
          </MenuItem>
        ))}
      </TextField>
      {missing ? (
        <Alert severity="warning">
          Run #{selected} is unavailable. Choose another run or refresh the list.
        </Alert>
      ) : (
        <RunAction {...{ name, submit }} id={run?.id} />
      )}
    </>
  );
}

function RunAction({ name, submit, id }: WorkflowProps & { id?: number }) {
  const detail = useRead(getRun, name === 'status' ? undefined : id);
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
      <EarlierNotes run={detail.data} />
      <Update key={id} run={detail.data} {...{ name, submit }} />
    </>
  );
}

function Start({ revision, submit, clear }: Controls) {
  const catalog = useRead(readCatalog, revision);
  const [name, select] = useState('');
  const { request, mode, setRequest } = useRunRequest(name);
  if (!catalog.data) return <Status error={catalog.error} label="Loading workflows…" />;
  const { workflows } = catalog.data;
  const workflow = workflows.find((item) => item.id === name);
  return (
    <>
      <TextField
        label="Workflow"
        select
        value={name}
        helperText={workflow?.description}
        onChange={(e) => {
          clear();
          if (!name) {
            setRequest?.(e.target.value, request, mode);
            setRequest?.('');
          }
          select(e.target.value);
        }}
      >
        {!!name && !workflow && (
          <MenuItem disabled value={name}>
            {name} · unavailable
          </MenuItem>
        )}
        {workflows.map((w) => (
          <MenuItem key={w.id} value={w.id}>
            {w.id}
          </MenuItem>
        ))}
      </TextField>
      <TextField
        label="Mode"
        select
        value={mode}
        onChange={(e) => {
          setRequest?.(name, request, e.target.value);
        }}
      >
        <MenuItem value="full">Full</MenuItem>
        <MenuItem value="plan">Plan · read only</MenuItem>
        {name === 'refactor' && <MenuItem value="review">Review · assessment only</MenuItem>}
      </TextField>
      <TextField
        label="Request and constraints"
        multiline
        minRows={3}
        value={request}
        onChange={(e) => {
          setRequest?.(name, e.target.value, mode);
        }}
      />
      <Button
        variant="contained"
        disabled={!workflow || !request.trim()}
        onClick={() => {
          submit({ name, request, mode }, () => {
            setRequest?.(name);
          });
        }}
      >
        Start run
      </Button>
    </>
  );
}

function Update({ run, name, submit }: WorkflowProps & { run: Run }) {
  const item = current(run);
  if (!item) return <Alert severity="info">Run complete</Alert>;
  return (
    <>
      <p>{run.request}</p>
      <strong>
        {item.position} · {item.stage} / {item.task.id}
      </strong>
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
  return (
    <>
      {approval && (
        <Alert severity="info">
          Only a person can approve this task.{' '}
          <Button href={runLink(run.id)}>Review run #{run.id}</Button>
        </Alert>
      )}
      <TextField
        select
        label="Status"
        value={status}
        onChange={(e) => {
          set(e.target.value);
        }}
      >
        {run.marks.map((value) => (
          <MenuItem key={value} value={value}>
            {labels[value]}
          </MenuItem>
        ))}
      </TextField>
      <TextField
        multiline
        minRows={3}
        label={
          item.operation === 'proposal' && status === 'done'
            ? 'Exact proposed stopslop.spec'
            : 'Evidence or reason'
        }
        required={status !== 'active'}
        value={note}
        onChange={(e) => {
          write(e.target.value);
        }}
      />
      <Button
        variant="contained"
        disabled={!status || (status !== 'active' && !note.trim())}
        onClick={() => {
          submit({ run: run.id, position: item.position, status, note });
        }}
      >
        Mark progress
      </Button>
    </>
  );
}
