import styled from '@emotion/styled';
import { Button, LinearProgress, MenuItem, TextField } from '@mui/material';
import { useState } from 'react';

import { MarkdownPreview } from '@/_components/markdown';
import { annotationsLink, documentLink } from '@/api/routes';

import {
  approvalFor,
  completedAssignments,
  current,
  finished,
  type Item,
  type Mark,
  previousRunLabel,
  type Progress,
  proposalFor,
  readyTasks,
  reviewTasks,
  type Run,
  runAnnotationsLabel,
  runLink,
  taskInstructions,
  workflowsLink,
} from './model';
import { EarlierNotes, useProgressNote, useRunRequest } from './recovery';
import { ReplacementLink, reviseLabel } from './revise';
import * as S from './styles';
import { canMark, needsDesigner, summaryFields } from './task';

const Mode = styled(TextField)`
  min-width: 104px;
`;

type StartProps = { name: string; start: (request: string, mode: string) => void };

export function Start({ start, name }: StartProps) {
  const { request, mode, setRequest } = useRunRequest(name);
  return (
    <S.Bar>
      <TextField
        fullWidth
        label="Run request"
        value={request}
        onChange={(e) => {
          setRequest?.(name, e.target.value, mode);
        }}
        multiline
        maxRows={3}
      />
      <Mode
        select
        label="Mode"
        value={mode}
        onChange={(e) => {
          setRequest?.(name, request, e.target.value);
        }}
      >
        <MenuItem value="full">Full</MenuItem>
        <MenuItem value="plan">Plan</MenuItem>
        {name === 'refactor' && <MenuItem value="review">Review</MenuItem>}
      </Mode>
      <Button
        variant="contained"
        disabled={!request.trim()}
        onClick={() => {
          start(request, mode);
        }}
      >
        Start run
      </Button>
    </S.Bar>
  );
}

const labels: Record<Mark, string> = {
  done: 'Done',
  active: 'Mark active',
  skipped: 'Skip',
  blocked: 'Block',
};

type MarkProps = {
  run: Run;
  item: Item;
  mark: (progress: Progress) => void;
};

export function marksFor(run: Run, item: Item) {
  return item.marks ?? run.marks;
}

type Approval = NonNullable<ReturnType<typeof approvalFor>>;

const goalLabel = 'Proposed business goal';

function approvalLabel(review: Approval) {
  if (review.kind === 'scope') return 'Approve guidance only';
  if (review.kind === 'setup')
    return review.goal ? 'Approve goal and architecture' : 'Approve architecture';
  return 'Approve task';
}

function Review({ review }: { review: Approval }) {
  if (review.kind === 'task') return null;
  const { goal } = review;
  return (
    <>
      {goal && (
        <>
          <strong>{goalLabel}</strong>
          <MarkdownPreview value={goal} />
        </>
      )}
      {review.kind === 'scope' ? (
        <>
          {!goal && <p>No completed goal is available.</p>}
          <strong>Scope priorities and proposed instruction updates</strong>
          {review.priorities ? (
            <MarkdownPreview value={review.priorities} />
          ) : (
            <p>No completed priorities are available.</p>
          )}
          <p>Approval covers guidance only. It does not authorize code removal.</p>
        </>
      ) : (
        <>
          <strong>Proposed architecture</strong>
          <pre>{review.specification ?? 'No completed specification is available.'}</pre>
          <p>
            {goal
              ? 'Approval covers the business goal and the exact specification shown above.'
              : 'Human approval applies only to the exact specification shown above.'}
          </p>
        </>
      )}
    </>
  );
}

function noteFields(run: Run, item: Item) {
  if (
    item.task.id === reviewTasks.goal &&
    (item.operation === 'goal_draft' || ['start_new', 'start_existing', 'scope'].includes(run.name))
  )
    return {
      label: goalLabel,
      helperText:
        'To mark done, enter the complete goal in Markdown. Start with # Goal and fill in every section of the project template.',
    };
  if (run.name === 'scope' && item.task.id === reviewTasks.priorities)
    return {
      label: 'Scope priorities',
      helperText: 'To mark done, include each decision and the exact proposed instruction updates.',
    };
  return summaryFields(item);
}

function Actions({ run, item, mark }: MarkProps) {
  const [note, set] = useProgressNote(run, item);
  const review = approvalFor(run, item);
  const send = (status: Mark) => {
    mark({ run: run.id, position: item.position, status, note });
  };
  return (
    <S.ItemFields>
      {item.operation === 'goal' && (
        <Button href={documentLink('goal')} target="_blank">
          Edit project goal
        </Button>
      )}
      {review && <Review review={review} />}
      <TextField
        label={
          item.operation === 'proposal'
            ? 'Progress note · exact proposed specification'
            : 'Progress note'
        }
        multiline
        minRows={2}
        value={note}
        onChange={(e) => {
          set(e.target.value);
        }}
        helperText={review ? 'Required to approve or block.' : 'Required unless marking active.'}
        {...noteFields(run, item)}
      />
      <S.Actions>
        {review && (
          <Button
            variant="contained"
            disabled={!review.ready || !canMark(item, 'done', note)}
            onClick={() => {
              send('done');
            }}
          >
            {approvalLabel(review)}
          </Button>
        )}
        {marksFor(run, item).map((status) => (
          <Button
            key={status}
            variant={status === 'done' ? 'contained' : 'text'}
            disabled={!canMark(item, status, note)}
            onClick={() => {
              send(status);
            }}
          >
            {labels[status]}
          </Button>
        ))}
      </S.Actions>
    </S.ItemFields>
  );
}

export function Snapshot({ item }: { item: Item }) {
  const { task, note, lessons } = item;
  return (
    <S.Snapshot>
      <strong>{task.description}</strong>
      {needsDesigner(task.id) && (
        <p>
          Give a fresh designer only the brief and confirmed constraints. Keep earlier proposals
          private.
        </p>
      )}
      <MarkdownPreview value={taskInstructions(task)} />
      {task.delegate && !needsDesigner(task.id) && <p>Delegated task</p>}
      {task.skills.map((id) => {
        const lesson = lessons.find((s) => s.id === id);
        return lesson ? (
          <details key={id}>
            <summary>{id}</summary>
            <MarkdownPreview value={lesson.body} />
          </details>
        ) : (
          <p key={id}>{id}</p>
        );
      })}
      {note && (
        <p>
          <b>Note</b> {note}
        </p>
      )}
    </S.Snapshot>
  );
}

type Execution = { run: Run; apply: () => void; mark: MarkProps['mark'] };

function Controls({ run, item, apply, mark }: Execution & { item: Item }) {
  const { text, approved } = proposalFor(run, item);
  return (
    <>
      {item.operation === 'apply' && (
        <S.ItemFields>
          <strong>
            Apply the approved specification to stopslop/stopslop.spec and update the lock.
          </strong>
          <pre>{text}</pre>
          {approved ? (
            <Button variant="outlined" onClick={apply}>
              Apply approved specification
            </Button>
          ) : (
            <p>Human approval of this proposal is required.</p>
          )}
          <p>Verify the lock and coverage before marking done.</p>
        </S.ItemFields>
      )}
      <Actions key={item.status + item.note} run={run} item={item} mark={mark} />
    </>
  );
}

export function RunDocument({ run }: { run: Run }) {
  if (!run.document_id) return null;
  return <Button href={documentLink(run.document_id)}>Run document</Button>;
}

function RunLinks({ run, next, revise }: { run: Run; next?: Item; revise: () => void }) {
  const { previous_run, superseded_by } = run;
  return (
    <S.Actions>
      {previous_run !== undefined && (
        <Button href={runLink(previous_run)}>
          {previousRunLabel}
          {previous_run}
        </Button>
      )}
      {superseded_by !== undefined && <ReplacementLink id={superseded_by} />}
      <RunDocument run={run} />
      <Button href={annotationsLink(run.id)}>{runAnnotationsLabel}</Button>
      {run.next_workflow && (
        <Button href={`${workflowsLink}/${run.next_workflow}`}>
          {run.next_workflow === 'scope' ? 'Review project scope' : 'Review reusable code'}
        </Button>
      )}
      {superseded_by === undefined && (!next || next.status === 'blocked') && (
        <Button variant="outlined" aria-haspopup="dialog" onClick={revise}>
          {reviseLabel}
        </Button>
      )}
    </S.Actions>
  );
}

export function useAssignment(run?: Run, clear?: () => void) {
  const [choice, select] = useState<{ run: number; position: number }>();
  if (!run) return { selected: undefined, picker: null };
  const position = choice?.run === run.id ? choice.position : undefined;
  const ready = readyTasks(run);
  const selected = ready.find((item) => item.position === position) ?? ready[0];
  const picker = ready.length > 1 && (
    <S.Actions role="group" aria-label="Ready tasks">
      <strong>Ready in parallel</strong>
      {ready.map((item) => (
        <Button
          key={item.position}
          aria-pressed={item === selected}
          variant={item === selected ? 'contained' : 'outlined'}
          onClick={() => {
            if (item === selected) return;
            clear?.();
            select({ run: run.id, position: item.position });
          }}
        >
          {item.position} · {item.task.id} · {item.status}
        </Button>
      ))}
    </S.Actions>
  );
  return { selected, picker };
}

export function Status({ run, mark, apply, revise }: Execution & { revise: () => void }) {
  const next = current(run);
  const { selected, picker } = useAssignment(run);
  const archived = run.superseded_by !== undefined;
  const total = run.items.length;
  const count = run.items.filter(finished).length;
  return (
    <S.Scroll>
      <S.Sheet>
        <S.SheetBar>
          <h2>
            #{run.id} · {run.name}
          </h2>
          <RunLinks {...{ run, next, revise }} />
          <strong>
            {count}/{total} ·{' '}
            {archived ? 'Archived · Read-only' : (selected?.status ?? next?.status ?? 'Complete')}
          </strong>
        </S.SheetBar>
        <LinearProgress
          aria-label={completedAssignments}
          variant="determinate"
          value={total ? (100 * count) / total : 100}
        />
        <S.Request>{run.request}</S.Request>
        <EarlierNotes run={run} />
        {picker}
        {run.items.map((item) => (
          <S.Item
            key={item.position}
            open={item === (selected ?? next)}
            data-current={item === selected}
          >
            <summary>
              {item.position}. {item.stage} / {item.task.id}
              {item.parallel && ' · Parallel'}
              <strong>{item.status}</strong>
            </summary>
            <Snapshot item={item} />
            {item === selected && <Controls {...{ run, item, apply, mark }} />}
          </S.Item>
        ))}
      </S.Sheet>
    </S.Scroll>
  );
}
