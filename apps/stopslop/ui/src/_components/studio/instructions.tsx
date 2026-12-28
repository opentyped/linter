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
import type { Workflow } from './model';
import { useRunRequest } from './recovery';

export type Selection = { stage: string; index: number; task: number };
type Props = { workflow: Workflow; selection: Selection; close: () => void };
type Stage = Schema['WorkflowPreviewResponse'];
type Assignment = Stage['assignments'][number];

function role({ task, operation }: Assignment['item']) {
  if (operation === 'approval') return 'Human approval';
  return task.delegate ? 'Delegate' : 'Coordinator';
}

// The coordinator receives one task and its lessons at a time. A draft has no run ID or prior evidence.
function markdown({ item, action }: Assignment, scope: string, request: string) {
  const { task, lessons } = item;
  const context = `Stage ${item.stage} · Task ${item.position} · ${role(item)}`;
  const sections = ['# ' + task.id, context, task.description];
  if (request.trim()) sections.push('## Run request', request);
  sections.push(
    '## Agent guidance',
    action,
    scope,
    '## When',
    task.when,
    '## Instructions',
    task.goal,
    '## Done when',
    task.done,
  );
  if (lessons.length) sections.push('## Skills');
  for (const lesson of lessons) sections.push('### ' + lesson.id, lesson.body);
  return sections.join('\n\n');
}

export function Instructions({ workflow, selection, close }: Props) {
  const dialog = useRef<HTMLDialogElement>(null);
  const { stage, index, task } = selection;
  const { mode, request } = useRunRequest(workflow.id);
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
          Stage {index + 1} · {stage}
        </h2>
        <span>{mode} mode</span>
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
        <StageTasks {...{ data, request, mode }} initial={task} />
      ) : (
        <S.Message role="status">No tasks in this stage run in {mode} mode.</S.Message>
      )}
    </S.Modal>
  );
}

function StageTasks({
  data,
  initial,
  request,
  mode,
}: {
  data: Stage;
  initial: number;
  request: string;
  mode: string;
}) {
  const [index, select] = useState(initial);
  const [raw, showSource] = useState(false);
  const active = data.assignments[index];
  const text = active ? markdown(active, data.scope, request) : '';
  return (
    <S.Body>
      <S.Tasks aria-label="Stage tasks">
        {data.assignments.map(({ item }, i) => (
          <button
            key={item.position}
            type="button"
            aria-pressed={index === i}
            onClick={() => {
              select(i);
            }}
          >
            <small>Task {item.position}</small>
            <strong>{item.task.id}</strong>
          </button>
        ))}
      </S.Tasks>
      {active ? (
        <S.Detail>
          <S.Toolbar>
            <span>
              {index + 1} of {data.assignments.length} · {role(active.item)}
            </span>
            <ViewMode raw={raw} showSource={showSource} />
            <Copy key={active.item.position} text={text} />
          </S.Toolbar>
          <S.Scroll
            key={active.item.position}
            role="region"
            aria-label="Agent instructions"
            tabIndex={0}
          >
            <small>
              {request.trim()
                ? 'Earlier task results are added during the run.'
                : 'The run request and earlier task results are added during the run.'}
            </small>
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
