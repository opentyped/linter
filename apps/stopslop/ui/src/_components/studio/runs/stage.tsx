import { useState } from 'react';

import type { Assignment, Run, StageState, Submission, TaskState } from '../model';
import { Actions } from '../styles';
import { coordinator } from '../workflow';
import { Reference } from './evidence';
import { Next, Preview, RunName } from './instructions';
import { Diff, Output } from './output';
import * as S from './styles';

export function State({ value }: { value: string }) {
  return <S.State data-state={value}>{value}</S.State>;
}

function Attempt({ attempt }: { attempt: Submission }) {
  return (
    <>
      <Actions>
        {attempt.outputs.map((output) => (
          <Output
            key={output.id}
            output={output}
            label={output.name === 'handoff' ? 'Handoff' : output.name}
          />
        ))}
      </Actions>
      <details open={attempt.verdict !== 'passed'}>
        <summary>Verification · {new Date(attempt.at).toLocaleString()}</summary>
        <S.Text>{JSON.stringify(attempt.verification, null, 2)}</S.Text>
      </details>
    </>
  );
}

function Task({ task, current }: { task: TaskState; current: boolean }) {
  const last = task.attempts.at(-1);
  const name = task.title?.trim() ?? task.alias;
  return (
    <section>
      <Actions>
        <strong>
          {task.position}. {name}
        </strong>
        {name !== task.task && <small>{task.task}</small>}
        {task.alias !== task.task && task.alias !== name && <small>as {task.alias}</small>}
        <State value={last?.verdict ?? (current ? 'current' : 'pending')} />
      </Actions>
      {last && <Attempt attempt={last} />}
      {task.attempts.length > 1 && (
        <details>
          <summary>Previous attempts ({task.attempts.length - 1})</summary>
          {task.attempts.slice(0, -1).map((attempt) => (
            <div key={attempt.id}>
              <State value={attempt.verdict} />
              <Attempt attempt={attempt} />
            </div>
          ))}
        </details>
      )}
    </section>
  );
}

type Props = { run: Run; stage: StageState; accept: (run: Run) => void };

function assignee(item: Assignment) {
  if (item.agent) return item.agent;
  if (item.role === coordinator.role) {
    if (item.status === 'waiting') return 'Awaiting groups';
    if (item.status === 'ready') return 'Awaiting reviewer';
  }
  return item.context;
}

function Group({ run, stage, item, accept }: Props & { item: Assignment }) {
  const live =
    run.status === 'active' &&
    stage.status === 'active' &&
    ['ready', 'active', 'blocked', 'conflict'].includes(item.status);
  const pending = item.tasks.find((task) => task.attempts.at(-1)?.verdict !== 'passed');
  return (
    <S.Group data-live={live}>
      <Actions>
        <strong>{item.role === coordinator.role ? coordinator.label : item.name}</strong>
        <State value={item.status} />
        <small>{assignee(item)}</small>
        {item.snapshot && (
          <Diff
            name={item.name}
            label={item.role === coordinator.role ? coordinator.label : 'Group'}
            changes={{ run: run.id, assignment: item.id }}
          />
        )}
      </Actions>
      <div>{item.objective}</div>
      {item.selected && <strong>Selected group · {item.selected}</strong>}
      <details>
        <summary>Assignment details</summary>
        <div>
          Assignment #<code>{item.id}</code>
        </div>
        <div>Context · {item.context}</div>
        {item.scope.length > 0 && <div>Scope · {item.scope.join(', ')}</div>}
        {item.worktree && (
          <div>
            Checkout · <code>{item.worktree}</code>
          </div>
        )}
        {item.snapshot && (
          <div>
            Snapshot · <code>{item.snapshot}</code>
          </div>
        )}
      </details>
      {item.tasks.map((task) => (
        <Task key={task.position} task={task} current={live && task === pending} />
      ))}
      {live && <Next {...{ run, stage, item, accept }} />}
    </S.Group>
  );
}

export function Stage(props: Props & { expanded: boolean }) {
  const { run, stage, expanded } = props;
  const [open, show] = useState(expanded);
  const groups = stage.assignments.filter((item) => item.role === 'group');
  const lead = stage.assignments.find((item) => item.role === coordinator.role);
  return (
    <S.Stage
      open={open}
      onToggle={(event) => {
        show(event.currentTarget.open);
      }}
    >
      <summary>
        <RunName id={stage.name} title={stage.title} position={stage.position} />
        {stage.status === 'unchanged' ? (
          <small>Policy and lock unchanged · No approval needed</small>
        ) : (
          <State value={stage.status} />
        )}
        {groups.length > 1 && (
          <small>
            {groups.length} parallel groups · {stage.consolidation}
          </small>
        )}
      </summary>
      {open && (
        <S.Stack>
          {stage.description?.trim() && <div>{stage.description}</div>}
          <Actions>
            <Preview run={run.id} stage={stage} />
            {stage.snapshot && (
              <>
                <Diff
                  label="Stage"
                  name={stage.name}
                  changes={{ run: run.id, stage: stage.position }}
                />
                <Reference label="Integrated snapshot" value={stage.snapshot} />
              </>
            )}
          </Actions>
          {groups.length > 0 && (
            <S.Groups>
              {groups.map((item) => (
                <Group key={item.id} {...props} item={item} />
              ))}
            </S.Groups>
          )}
          {lead && <Group {...props} item={lead} />}
        </S.Stack>
      )}
    </S.Stage>
  );
}
