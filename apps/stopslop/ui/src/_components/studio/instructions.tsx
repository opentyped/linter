import Close from '@mui/icons-material/Close';
import ContentCopy from '@mui/icons-material/ContentCopy';
import Button from '@mui/material/Button';
import IconButton from '@mui/material/IconButton';
import { useCallback, useEffect, useReducer, useRef, useState } from 'react';

import { Loading } from '@/_components/loading';
import { MarkdownPreview } from '@/_components/markdown';
import { previewStage, type Schema } from '@/api/http';
import { useResource } from '@/store/app';

import * as S from './instruction-styles';
import { taskInstructions, type Workflow } from './model';
import { ownerApproval, requiresApproval } from './task';
import { readableName, taskTitle } from './workflow';

export type Selection = { stage: string; index: number; task: number };
type Props = { workflow: Workflow; selection: Selection; close: () => void };
type Stage = Schema['WorkflowPreviewResponse'];
type Assignment = Stage['assignments'][number];

function markdown({ task, lessons, group, position, objective }: Assignment, scope: string) {
  const sections = [
    '# ' + taskTitle(task),
    readableName(group) + ' · Task ' + String(position) + ' · `' + task.id + '`',
    ...(requiresApproval(task) ? [ownerApproval] : []),
    scope,
    objective,
    task.description,
    taskInstructions(task),
    '## Outputs',
    '```json\n' + JSON.stringify(task.outputs, null, 2) + '\n```',
  ];
  if (lessons.length) sections.push('## Skills');
  for (const lesson of lessons) sections.push('### ' + lesson.id, lesson.body);
  return sections.join('\n\n');
}

export function Instructions({ workflow, selection, close }: Props) {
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
          {workflow.id === 'refactor' && <option value="review">Review</option>}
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

function StageTasks({ data, initial, mode }: { data: Stage; initial: number; mode: string }) {
  const [index, select] = useState(initial);
  const [raw, showSource] = useState(false);
  const active = data.assignments[index];
  const text = active ? markdown(active, data.scope) : '';
  return (
    <S.Body>
      <S.Tasks aria-label="Stage tasks">
        {data.assignments.map(({ group, position, task }, i) => (
          <button
            key={i}
            type="button"
            aria-pressed={index === i}
            onClick={() => {
              select(i);
            }}
          >
            <small>
              {readableName(group)} · {position}
            </small>
            <strong title={task.id}>{taskTitle(task)}</strong>
          </button>
        ))}
      </S.Tasks>
      {active ? (
        <S.Detail>
          <S.Toolbar>
            <span>
              {index + 1} of {data.assignments.length} · {readableName(active.group)}
            </span>
            <ViewMode raw={raw} showSource={showSource} />
            <Copy key={index} text={text} />
          </S.Toolbar>
          <S.Scroll
            key={index}
            role="region"
            aria-label={requiresApproval(active.task) ? 'Owner approval' : 'Agent instructions'}
            tabIndex={0}
          >
            <small>The run request and earlier task results are added during the run.</small>
            <Content text={text} raw={raw} />
          </S.Scroll>
        </S.Detail>
      ) : (
        <S.Message role="status">
          This task is excluded in {mode} mode. Choose a task from the list.
        </S.Message>
      )}
    </S.Body>
  );
}

function ViewMode({ raw, showSource }: { raw: boolean; showSource: (raw: boolean) => void }) {
  return (
    <div role="group" aria-label="Instruction view">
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
