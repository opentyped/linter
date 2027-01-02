import Close from '@mui/icons-material/Close';
import ContentCopy from '@mui/icons-material/ContentCopy';
import Button from '@mui/material/Button';
import IconButton from '@mui/material/IconButton';
import { type ReactNode, useCallback, useEffect, useReducer, useRef, useState } from 'react';

import { Loading } from '@/_components/loading';
import { MarkdownPreview } from '@/_components/markdown';
import { assignmentInstructions, previewStage, type Schema } from '@/api/http';
import { useResource } from '@/store/app';

import * as S from './instruction-styles';
import type { Workflow } from './model';
import {
  agentLabel,
  changedAssignment,
  outputList,
  ownerApproval,
  requiresApproval,
  taskInstructions,
} from './task';
import { coordinator, readableName, taskTitle } from './workflow';

export type Selection = { stage: string; index: number; task: number };
type Props = { review: boolean; workflow: Workflow; selection: Selection; close: () => void };
type Stage = Schema['WorkflowPreviewResponse'];
type Assignment = Stage['assignments'][number];

function previewMarkdown(
  { task, lessons, group, position, objective, output_guide }: Assignment,
  scope: string,
) {
  const sections = [
    '# ' + taskTitle(task),
    readableName(group) + ' · Task ' + String(position) + ' · `' + task.id + '`',
    ...(requiresApproval(task) ? [ownerApproval] : []),
    scope,
    objective,
    task.description,
    taskInstructions(task),
    output_guide ?? '## Outputs\n\n' + outputList(task.outputs),
  ];
  if (lessons.length) sections.push('## Skills');
  for (const lesson of lessons) sections.push('### ' + lesson.id, lesson.body);
  return sections.join('\n\n');
}

export function Instructions({ review, workflow, selection, close }: Props) {
  const dialog = useRef<HTMLDialogElement>(null);
  const { stage, index, task } = selection;
  const [mode, setMode] = useState('full');
  const [attempt, retry] = useReducer((value: number) => value + 1, 0);
  const load = useCallback(
    (signal: AbortSignal) => previewStage({ workflow, stage, mode }, signal),
    [workflow, stage, mode],
  );
  const { data, error } = useResource(load, attempt);

  useEffect(() => {
    const element = dialog.current;
    if (element && !element.open) element.showModal();
  }, []);

  return (
    <S.Modal ref={dialog} aria-labelledby="stage-name" onClose={close}>
      <header>
        <h2 id="stage-name">
          Stage {index + 1} · {workflow.stages[index]?.title ?? readableName(stage)}
        </h2>
        <select
          aria-label="Preview mode"
          value={mode}
          onChange={(e) => {
            setMode(e.target.value);
          }}
        >
          <option value="full">Full</option>
          <option value="plan">Plan</option>
          {review && <option value="review">Review</option>}
        </select>
        <IconButton
          aria-label="Close instructions"
          size="small"
          onClick={() => {
            dialog.current?.close();
          }}
        >
          <Close fontSize="small" />
        </IconButton>
      </header>
      {!data ? (
        error ? (
          <S.Message role="alert">
            {error}
            <Button onClick={retry}>Retry</Button>
          </S.Message>
        ) : (
          <Loading label="Loading instructions…" />
        )
      ) : data.assignments.length ? (
        <StageTasks {...{ data, mode }} initial={task} />
      ) : (
        <S.Message role="status">{data.scope}</S.Message>
      )}
    </S.Modal>
  );
}

function groupLabel(name: string) {
  return name === coordinator.role ? coordinator.label : readableName(name);
}

function TaskList({
  data,
  selected,
  preview,
  choose,
}: {
  data: Stage;
  selected: number;
  preview: boolean;
  choose: (index: number) => void;
}) {
  const parallel =
    new Set(
      data.assignments.map((entry) => entry.group).filter((name) => name !== coordinator.role),
    ).size > 1;
  return (
    <S.Tasks aria-label="Stage tasks">
      {data.assignments.map(({ group, position, task }, i) => (
        <button
          key={i}
          type="button"
          aria-pressed={selected === i}
          onClick={() => {
            choose(i);
          }}
        >
          <small>
            {preview || parallel || group === coordinator.role
              ? groupLabel(group) + ' · '
              : 'Task '}
            {position}
          </small>
          <strong title={task.id}>{taskTitle(task)}</strong>
        </button>
      ))}
    </S.Tasks>
  );
}

export function StageTasks({
  data,
  initial,
  mode,
  onSelect,
  current,
}: {
  data: Stage;
  initial: number;
  mode?: string;
  onSelect?: (index: number) => void;
  current?: (entry: Assignment) => string | undefined;
}) {
  const [index, select] = useState(initial);
  const active = data.assignments[index];
  const live = active && current?.(active);
  return (
    <S.Body>
      <TaskList
        data={data}
        selected={index}
        preview={!!mode}
        choose={(i) => {
          select(i);
          onSelect?.(i);
        }}
      />
      {active && live ? (
        <AgentInstructions
          key={live + '-' + String(active.position)}
          assignment={live}
          position={active.position}
          task={active.task.id}
        />
      ) : active ? (
        <SavedTask data={data} index={index} active={active} mode={mode} />
      ) : (
        <S.Message role="status">
          This task is excluded in {mode} mode. Choose a task from the list.
        </S.Message>
      )}
    </S.Body>
  );
}

function SavedTask({
  data,
  index,
  active,
  mode,
}: {
  data: Stage;
  index: number;
  active: Assignment;
  mode?: string;
}) {
  const [raw, showSource] = useState(false);
  const subtitle = mode ? groupLabel(active.group) : active.markdown ? agentLabel : 'Task preview';
  const text = active.markdown ?? previewMarkdown(active, data.scope);
  return (
    <S.Detail>
      <S.Toolbar>
        <span>
          {index + 1} of {data.assignments.length} · {subtitle}
        </span>
        <ViewMode raw={raw} showSource={showSource} />
        <Copy key={index} text={text} />
      </S.Toolbar>
      <S.Scroll
        key={index}
        role="region"
        aria-label={requiresApproval(active.task) ? 'Owner approval' : agentLabel}
        tabIndex={0}
      >
        {mode && <small>The run request and earlier task results are added during the run.</small>}
        {!mode && !active.markdown && (
          <small>No agent message was recorded. This preview uses the saved task definition.</small>
        )}
        <Content text={text} raw={raw} />
      </S.Scroll>
    </S.Detail>
  );
}

type AgentProps = {
  assignment: string;
  position: number;
  task: string;
  children?: ReactNode;
};

// The server renders exactly the Markdown returned by workflow_claim, including visibility limits.
export function AgentInstructions({ assignment, position, task, children }: AgentProps) {
  const [attempt, retry] = useState(0);
  const load = useCallback(() => assignmentInstructions(assignment), [assignment]);
  const { data, error } = useResource(load, attempt);
  if (error)
    return (
      <S.Message role="alert">
        {error}{' '}
        <Button
          size="small"
          onClick={() => {
            retry(attempt + 1);
          }}
        >
          Retry
        </Button>
      </S.Message>
    );
  if (!data) return <S.Message role="status">Loading agent instructions…</S.Message>;
  if (data.position !== position || data.task !== task) {
    return <S.Message role="alert">{changedAssignment}</S.Message>;
  }
  return (
    <MarkdownResult text={data.markdown} label={agentLabel}>
      {children}
    </MarkdownResult>
  );
}

type ResultProps = { text: string; label?: string; children?: ReactNode };

export function MarkdownResult({ text, label, children }: ResultProps) {
  const [raw, showSource] = useState(false);
  return (
    <S.Detail>
      <S.Toolbar>
        {label && <span>{label}</span>}
        <ViewMode raw={raw} showSource={showSource} />
        <Copy text={text} />
      </S.Toolbar>
      <S.Scroll role="region" aria-label={label ?? 'Task output'} tabIndex={0}>
        <Content text={text} raw={raw} />
        {children}
      </S.Scroll>
    </S.Detail>
  );
}

function ViewMode({ raw, showSource }: { raw: boolean; showSource: (raw: boolean) => void }) {
  return (
    <div role="group" aria-label="Preview or source">
      <button
        type="button"
        aria-pressed={!raw}
        onClick={() => {
          showSource(false);
        }}
      >
        Preview
      </button>
      <button
        type="button"
        aria-pressed={raw}
        onClick={() => {
          showSource(true);
        }}
      >
        Markdown
      </button>
    </div>
  );
}

function Content({ text, raw }: { text: string; raw: boolean }) {
  if (raw) return <pre>{text}</pre>;
  return <MarkdownPreview value={text} />;
}

function Copy({ text }: { text: string }) {
  const [feedback, show] = useState('');

  async function copy() {
    try {
      await navigator.clipboard.writeText(text);
      show('Copied');
    } catch {
      show('Copy unavailable. Select the Markdown manually.');
    }
  }

  useEffect(() => {
    if (!feedback) return;
    const timer = window.setTimeout(() => {
      show('');
    }, 3500);
    return () => {
      window.clearTimeout(timer);
    };
  }, [feedback]);
  return (
    <>
      <Button
        size="small"
        startIcon={<ContentCopy />}
        onClick={() => {
          void copy();
        }}
      >
        Copy Markdown
      </Button>
      {feedback && <span role="status">{feedback}</span>}
    </>
  );
}
