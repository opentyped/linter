import Check from '@mui/icons-material/Check';
import ExpandMore from '@mui/icons-material/ExpandMore';
import { Alert, Button, Tooltip } from '@mui/material';
import { useState } from 'react';

import { liveAssignment, pendingTask } from '../history';
import type { Assignment, Run, StageState, Submission, TaskState } from '../model';
import { Actions } from '../styles';
import { coordinator, readableName } from '../workflow';
import { Reference, Verification } from './evidence';
import { Next } from './instructions';
import { Output } from './output';
import { ReviewActions } from './review';
import * as S from './styles';

export function State({ value }: { value: string }) {
  return <S.State data-state={value}>{value}</S.State>;
}

function Attempt({ attempt }: { attempt: Submission }) {
  return (
    <>
      {attempt.outputs.length > 0 && (
        <Actions>
          {attempt.outputs.map((output) => (
            <Output key={output.id} output={output} />
          ))}
        </Actions>
      )}
      <details open={attempt.verdict !== 'passed'}>
        <summary>Verification · {new Date(attempt.at).toLocaleString()}</summary>
        <Verification value={attempt.verification} />
      </details>
    </>
  );
}

function TaskName({ task }: { task: TaskState }) {
  const hint = task.task === task.alias ? task.task : task.task + ' · ' + task.alias;
  return (
    <Tooltip describeChild title={hint}>
      <strong tabIndex={0}>{task.title?.trim() ?? readableName(task.alias)}</strong>
    </Tooltip>
  );
}

// A successful reclaim keeps the pause in history while this task continues.
function shownAttempt(task: TaskState, live?: Assignment) {
  const last = task.attempts.at(-1);
  if (live && last?.verdict === 'blocked' && live.status !== 'blocked') return;
  return last;
}

function PastAttempts({ task, shown }: { task: TaskState; shown: Submission | undefined }) {
  const attempts = shown ? task.attempts.slice(0, -1) : task.attempts;
  if (!attempts.length) return null;
  return (
    <details>
      <summary>Previous attempts ({attempts.length})</summary>
      {attempts.map((attempt) => (
        <div key={attempt.id}>
          <State value={attempt.verdict} />
          <Attempt attempt={attempt} />
        </div>
      ))}
    </details>
  );
}

type Props = { run: Run; stage: StageState; accept: (run: Run) => void };
type GroupProps = Props & { item: Assignment };

function groupName(item: Assignment) {
  return item.role === coordinator.role ? coordinator.label : readableName(item.name);
}

function AssignmentDetails({ run, stage, item }: GroupProps) {
  return (
    <details>
      <summary>Assignment details</summary>
      <S.Row>
        <span>
          {groupName(item)} · <code>#{item.id}</code> · {item.context}
        </span>
        {item.snapshot && <ReviewActions run={run} stage={stage} item={item} />}
      </S.Row>
      <div>{item.objective}</div>
      {item.agent && <div>Agent · {item.agent}</div>}
      {item.scope.length > 0 && <div>Scope · {item.scope.join(', ')}</div>}
      {item.worktree && (
        <div>
          Checkout · <code>{item.worktree}</code>
        </div>
      )}
      {item.snapshot && <Reference label="Snapshot" value={item.snapshot} />}
    </details>
  );
}

function Current(props: GroupProps & { task: TaskState; last: Submission | undefined }) {
  const { item, task, last } = props;
  return (
    <S.Current data-live="true">
      <S.Row>
        <div>
          <Actions>
            <Tooltip
              describeChild
              title={[groupName(item), item.agent, item.objective].filter(Boolean).join(' · ')}
            >
              <small tabIndex={0}>
                Task {task.position} of {item.tasks.length}
              </small>
            </Tooltip>
            {item.status !== 'active' && <State value={item.status} />}
          </Actions>
          <TaskName task={task} />
        </div>
        <Next {...props} />
      </S.Row>
      {last && (
        <Alert severity="warning">
          {last.verdict === 'rejected' && <strong>Last attempt rejected</strong>}
          <Verification value={last.verification} />
        </Alert>
      )}
    </S.Current>
  );
}

type ListProps = GroupProps & { expanded: boolean };

function Step({ task, current, ...props }: ListProps & { task: TaskState; current: boolean }) {
  const last = shownAttempt(task, current ? props.item : undefined);
  const passed = last?.verdict === 'passed';
  const state = current ? 'current' : (last?.verdict ?? 'pending');
  return (
    <S.Step aria-current={current ? 'step' : undefined} data-step={state}>
      <S.Marker title={state} aria-label={state}>
        {passed ? <Check fontSize="inherit" /> : task.position}
      </S.Marker>
      <div>
        {current ? (
          <Current {...props} task={task} last={last} />
        ) : (
          <>
            <TaskName task={task} />
            {last && <Attempt attempt={last} />}
          </>
        )}
        {props.expanded && <PastAttempts task={task} shown={last} />}
      </div>
    </S.Step>
  );
}

function Group({ parallel, ...props }: ListProps & { parallel: boolean }) {
  const { item, expanded, run, stage } = props;
  const live = run.status === 'active' && stage.status === 'active' && liveAssignment(item);
  if (!live && !expanded) return null;
  const pending = live && pendingTask(item);
  const lead = item.role === coordinator.role;
  return (
    <S.Group>
      {(parallel || lead) && (
        <S.Row>
          <Actions>
            <strong>{groupName(item)}</strong>
            {!live && <State value={item.status} />}
          </Actions>
          {item.selected && <span>Selected group · {item.selected}</span>}
        </S.Row>
      )}
      {item.tasks.map(
        (task) =>
          (expanded || task === pending) && (
            <Step key={task.position} task={task} current={task === pending} {...props} />
          ),
      )}
      {expanded && <AssignmentDetails {...props} />}
    </S.Group>
  );
}

function LeadReview({ item, expanded, ...props }: ListProps) {
  const { run, stage } = props;
  if (run.status === 'active' && stage.status === 'active' && liveAssignment(item)) {
    return <Group {...props} item={item} expanded={expanded} parallel={false} />;
  }
  if (!expanded || item.status === 'waiting') return null;
  return (
    <S.PastReview>
      <summary>Review details{item.selected && ' · Selected group · ' + item.selected}</summary>
      <Group {...props} item={item} expanded parallel={false} />
    </S.PastReview>
  );
}

function StageBody(props: Props) {
  const { run, stage } = props;
  const [results, toggle] = useState(false);
  const groups = stage.assignments.filter((item) => item.role === 'group');
  const lead = stage.assignments.find((item) => item.role === coordinator.role);
  const handoff = lead?.tasks
    .at(-1)
    ?.attempts.at(-1)
    ?.outputs.find((out) => out.name === 'handoff');
  const parallel = groups.length > 1;
  return (
    <S.Stack>
      {stage.status === 'unchanged' && (
        <small>Policy and lock unchanged · No approval needed</small>
      )}
      <S.Groups>
        {groups.map((item) => (
          <Group key={item.id} {...props} item={item} expanded={results} parallel={parallel} />
        ))}
      </S.Groups>
      {lead && <LeadReview {...props} item={lead} expanded={results} />}
      <S.Row>
        {stage.assignments.length > 0 && (
          <Button
            size="small"
            color="inherit"
            aria-expanded={results}
            onClick={() => {
              toggle(!results);
            }}
            startIcon={<ExpandMore sx={{ transform: results ? 'rotate(180deg)' : 'none' }} />}
          >
            Tasks and results
          </Button>
        )}
        <Actions>
          {handoff && <Output output={handoff} />}
          <ReviewActions run={run} stage={stage} />
        </Actions>
      </S.Row>
      {results && stage.snapshot && (
        <Reference label="Integrated snapshot" value={stage.snapshot} />
      )}
    </S.Stack>
  );
}

export function Stage(props: Props & { expanded: boolean }) {
  const { stage, expanded } = props;
  const [open, show] = useState(expanded);
  const count = stage.assignments.filter((item) => item.role === 'group').length;
  const hint = [
    stage.name,
    stage.description,
    count > 1 && String(count) + ' parallel groups · ' + stage.consolidation,
  ]
    .filter(Boolean)
    .join(' · ');
  return (
    <S.Stage
      open={open}
      onToggle={(event) => {
        show(event.currentTarget.open);
      }}
    >
      <Tooltip describeChild title={hint}>
        <summary>
          <strong>
            {!expanded && String(stage.position) + '. '}
            {stage.title?.trim() ?? readableName(stage.name)}
          </strong>
          {(!expanded || stage.status !== 'active') && <State value={stage.status} />}
        </summary>
      </Tooltip>
      {open && <StageBody {...props} />}
    </S.Stage>
  );
}
