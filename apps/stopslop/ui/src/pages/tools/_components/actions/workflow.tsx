import { Alert, Button, MenuItem, TextField } from '@mui/material';
import { useCallback, useState } from 'react';

import { progress } from '@/_components/loading';
import { MarkdownPreview } from '@/_components/markdown';
import { Status } from '@/_components/status';
import { useRead } from '@/_components/studio/history';
import type { Assignment, Run, StageState } from '@/_components/studio/model';
import { coordinator } from '@/_components/studio/workflow';
import { getRun, listRuns, runBrief, type Schema } from '@/api/http';
import { runLink, workflowsLink } from '@/api/routes';
import { resolveConflicts, toolLabel, workflowTools as workflow } from '@/api/tools';
import { draftGuard } from '@/route';
import { useResource } from '@/store/app';

import { Consolidate, Delivery } from './delivery';
import type { Controls, FormProps, WorkflowName } from './model';
import { Changes, ReadOutput } from './pages';
import { RunSelect } from './run-select';
import * as S from './styles';

type Props = Controls & { name: WorkflowName; busy: boolean };

export function Workflow(props: Props) {
  const { name, clear, revision, busy } = props;
  const [attempt, retry] = useState(0);
  const [dirty, edit] = useState(false);
  const controls = { ...props, revision: revision + attempt };

  function reset() {
    if (!draftGuard.canLeave(dirty)) return false;
    edit(false);
    clear();
    return true;
  }

  function submit(args: Record<string, unknown>) {
    props.submit(args, () => {
      edit(false);
    });
  }

  return (
    <>
      {name === workflow.output ? (
        <ReadOutput {...controls} />
      ) : (
        <>
          <draftGuard.UnsavedChanges dirty={dirty} saving={busy} />
          <Picker {...controls} {...{ reset, edit, submit }} />
        </>
      )}
      <S.Links>
        <Button href={workflowsLink}>Open workflows</Button>
        <Button
          onClick={() => {
            if (reset()) retry((n) => n + 1);
          }}
        >
          Refresh
        </Button>
      </S.Links>
    </>
  );
}

type Selection = Props & { reset: () => boolean; edit: (dirty: boolean) => void };

function usePicker({ name, revision }: Selection) {
  const [id, select] = useState<number>();
  const list = useRead(listRuns, revision);
  const status = name === workflow.status;
  const inspect = status || name === workflow.diff;
  // Keep the selected run visible when consolidation moves it to review.
  const runs = list.data?.filter((row) => inspect || row.status === 'active' || row.id === id);
  const selected = runs?.find((row) => row.id === id);
  const eligible = selected && (inspect || selected.status === 'active');
  const detail = useRead(getRun, !status && eligible ? id : undefined, revision);
  return { runs, error: list.error, id, select, status, inspect, selected, eligible, detail };
}

function Picker(props: Selection) {
  const { reset, submit } = props;
  const { runs, error, id, select, status, inspect, selected, eligible, detail } = usePicker(props);
  if (!runs) return <Status label={progress.runs} error={error} />;
  return (
    <>
      <RunSelect
        {...{ runs, id }}
        empty={status ? 'Latest run' : undefined}
        select={(next) => {
          if (reset()) select(next);
        }}
      />
      {!runs.length && <p>No {inspect ? '' : 'active '}runs. Ask your agent to run a workflow.</p>}
      {selected && <a href={runLink(selected.id)}>Open run #{selected.id} for review</a>}
      {status ? (
        <Button
          variant="contained"
          disabled={!runs.length || (!!id && !selected)}
          onClick={() => {
            submit(id ? { run: id } : {});
          }}
        >
          View status
        </Button>
      ) : (
        eligible &&
        (detail.data ? (
          <RunForm key={id} {...props} run={detail.data} />
        ) : (
          <Status label={progress.run} error={detail.error} />
        ))
      )}
    </>
  );
}

function RunForm(props: Selection & { run: Run }) {
  const { run, name, submit, clear } = props;
  const stage = run.stages.find((stage) => stage.status === 'active');
  if (name === workflow.diff) return <Changes {...{ run, submit, clear }} />;
  if (!stage || run.status !== 'active') return <p>This run has no active stage.</p>;
  return <Assignments {...props} stage={stage} />;
}

function available(item: Assignment, name: WorkflowName) {
  if (name === workflow.submit) return item.role === 'group' && item.status === 'active';
  if (name === workflow.consolidate)
    return item.role === coordinator.role && item.status === 'active';
  return ['ready', 'active', 'blocked', 'conflict'].includes(item.status);
}

function Assignments({
  name,
  stage,
  run,
  reset,
  edit,
  submit,
}: Selection & { run: Run; stage: StageState }) {
  const [id, choose] = useState('');
  const choices = stage.assignments.filter((item) => available(item, name));
  const item = choices.find((item) => item.id === id);
  const load = useCallback(() => runBrief(id), [id]);
  const brief = useResource(load, 0, !!item && name !== workflow.brief);
  if (!choices.length) {
    const review = stage.assignments.some((entry) => entry.role === coordinator.role);
    const help = review
      ? 'After all groups finish, the main agent reviews the results.'
      : 'The last verified task finishes this stage automatically.';
    return (
      <Alert severity="info">
        {name === workflow.consolidate
          ? help
          : 'No eligible assignment. Check the run or claim a ready group.'}
      </Alert>
    );
  }
  return (
    <>
      <strong>
        {stage.title ?? stage.name}
        {stage.assignments.filter((entry) => entry.role === 'group').length > 1 &&
          ' · ' + stage.consolidation}
      </strong>
      <TextField
        select
        required
        label="Assignment"
        value={id}
        onChange={(event) => {
          if (reset()) choose(event.target.value);
        }}
      >
        {choices.map((option) => (
          <MenuItem key={option.id} value={option.id}>
            {option.role === coordinator.role ? coordinator.label : option.name} · {option.status} ·{' '}
            {option.id}
          </MenuItem>
        ))}
      </TextField>
      {item && <p>{item.objective}</p>}
      {name === workflow.brief ? (
        <Button
          variant="contained"
          disabled={!item}
          onClick={() => {
            submit({ assignment: id });
          }}
        >
          Read brief
        </Button>
      ) : (
        item &&
        (brief.data ? (
          <S.Fields
            key={id}
            onChange={() => {
              edit(true);
            }}
          >
            <AssignmentForm {...{ stage, name, item, submit }} run={run.id} brief={brief.data} />
          </S.Fields>
        ) : (
          <Status label="Loading assignment brief…" error={brief.error} />
        ))
      )}
    </>
  );
}

type TaskProps = FormProps & { item: Assignment; stage: StageState };

function AssignmentForm({
  name,
  brief,
  run,
  item,
  stage,
  submit,
}: TaskProps & {
  name: WorkflowName;
  brief: Schema['Brief'];
  run: number;
}) {
  const pending = item.tasks.find((task) => task.attempts.at(-1)?.verdict !== 'passed');
  if (
    brief.run !== run ||
    brief.assignment !== item.id ||
    brief.stage !== stage.name ||
    brief.position !== pending?.position ||
    brief.task.id !== pending.task
  )
    return <Alert severity="warning">Assignment changed. Refresh the run.</Alert>;
  if (brief.approval)
    return (
      <Alert severity="info">
        Only the owner can <a href={runLink(run)}>review this proposal in the run</a>.
      </Alert>
    );
  return (
    <>
      <strong>
        {brief.position} · {brief.task.id}
      </strong>
      <MarkdownPreview value={brief.instruction} />
      {brief.worktree && <code>{brief.worktree}</code>}
      {!!brief.conflicts.length && (
        <Alert severity="warning">{resolveConflicts(brief.conflicts)}</Alert>
      )}
      {name === workflow.claim ? (
        <Claim {...{ stage, item, submit }} />
      ) : name === workflow.submit ? (
        <Delivery {...{ brief, submit }} />
      ) : (
        <Consolidate {...{ stage, item, submit }} />
      )}
    </>
  );
}

function Claim({ stage, item, submit }: TaskProps) {
  const [agent, set] = useState(item.agent ?? '');
  const [select, choose] = useState(item.selected ?? '');
  const compare = item.role === coordinator.role && stage.consolidation === 'compare';
  const conflict = stage.assignments.some((other) => other !== item && other.agent === agent);
  const valid = agent.trim() && new TextEncoder().encode(agent).length <= 128 && !conflict;
  return (
    <>
      <TextField
        required
        label="Agent identity"
        value={agent}
        disabled={!!item.agent}
        error={!!agent && !valid}
        helperText={
          conflict
            ? 'This agent already owns another assignment.'
            : 'Unique delegate name, up to 128 bytes.'
        }
        onChange={(event) => {
          set(event.target.value);
        }}
      />
      {compare && (
        <TextField
          select
          required
          label="Selected alternative"
          value={select}
          disabled={!!item.selected}
          onChange={(event) => {
            choose(event.target.value);
          }}
        >
          {stage.assignments
            .filter((group) => group.role === 'group')
            .map((group) => (
              <MenuItem key={group.id} value={group.name}>
                {group.name}
              </MenuItem>
            ))}
        </TextField>
      )}
      <Button
        variant="contained"
        disabled={!valid || (compare && !select)}
        onClick={() => {
          submit({
            assignment: item.id,
            agent,
            ...(compare && { select }),
          } satisfies Schema['Claim']);
        }}
      >
        {item.agent ? 'Resume assignment' : toolLabel(workflow.claim)}
      </Button>
    </>
  );
}
