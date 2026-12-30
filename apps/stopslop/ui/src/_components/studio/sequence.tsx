import Add from '@mui/icons-material/Add';
import EditOutlined from '@mui/icons-material/EditOutlined';
import FolderOutlined from '@mui/icons-material/FolderOutlined';
import NotesOutlined from '@mui/icons-material/NotesOutlined';
import VisibilityOffOutlined from '@mui/icons-material/VisibilityOffOutlined';
import VisibilityOutlined from '@mui/icons-material/VisibilityOutlined';
import { Button } from '@mui/material';
import { useLayoutEffect, useRef, useState } from 'react';

import { Instructions, type Selection } from './instructions';
import { newStage, type Stage, type Task, type Workflow } from './model';
import * as Outputs from './outputs';
import * as S from './sequence-styles';
import { StageEditor } from './stage';
import {
  contextDescriptions,
  contextLabels,
  coordinatorPosition,
  groupTitle,
  localName,
  policyChanged,
  readableName,
  stagePurpose,
  stageTitle,
  strategy,
  taskId,
  taskTitle,
  uniqueName,
} from './workflow';

type Props = {
  workflow: Workflow;
  tasks: Task[];
  change: (stages: Stage[]) => void;
  creating: boolean;
};

type Focus = { stage: number; group: number };

function useStageEditor(creating: boolean) {
  const [selected, select] = useState<Focus | undefined>(
    creating ? { stage: 0, group: 0 } : undefined,
  );
  const list = useRef<HTMLElement>(null);
  const opener = useRef<HTMLElement | null>(null);

  function edit(stage: number, group: number) {
    const source = document.activeElement;
    if (source instanceof HTMLElement && list.current?.contains(source)) opener.current = source;
    select({ stage, group });
  }

  function close() {
    select(undefined);
  }

  useLayoutEffect(() => {
    if (!selected) opener.current?.focus({ preventScroll: true });
  }, [selected]);

  return { list, selected, edit, close };
}

export function Sequence({ workflow, tasks, change, creating }: Props) {
  const { stages } = workflow;
  const [preview, show] = useState<Selection>();
  const { list, selected, edit, close } = useStageEditor(creating);

  function insert(index: number) {
    const name = uniqueName(
      'stage',
      stages.map((s) => s.name),
    );
    change(stages.toSpliced(index, 0, newStage(name)));
    edit(index, 0);
  }

  function open(index: number, task: number) {
    show({ stage: stages[index]?.name ?? '', index, task });
  }

  return (
    <S.Layout>
      <S.List ref={list} aria-label="Stages">
        <S.Steps>
          {stages.map((stage, index) => (
            <StageRow
              key={index}
              stage={stage}
              tasks={tasks}
              next={stages[index + 1]}
              index={index}
              selected={selected?.stage === index ? selected.group : undefined}
              edit={(group) => {
                edit(index, group);
              }}
              preview={(task) => {
                open(index, task);
              }}
            />
          ))}
          <li>
            <Button
              aria-label="Add stage"
              startIcon={<Add />}
              onClick={() => {
                insert(stages.length);
              }}
            >
              Add stage
            </Button>
          </li>
        </S.Steps>
        {stages.length > 5 && <StageIndex stages={stages} list={list} />}
      </S.List>
      {selected && (
        <StageEditor
          {...{ stages, tasks, change, edit, insert, close }}
          index={selected.stage}
          group={selected.group}
          preview={(task) => {
            open(selected.stage, task);
          }}
        />
      )}
      {preview && (
        <Instructions
          workflow={workflow}
          selection={preview}
          close={() => {
            show(undefined);
          }}
        />
      )}
    </S.Layout>
  );
}

function StageIndex({
  stages,
  list,
}: {
  stages: Stage[];
  list: React.RefObject<HTMLElement | null>;
}) {
  return (
    <S.Index aria-label="Jump to stage">
      <strong>Jump to stage</strong>
      {stages.map((stage, index) => (
        <button
          key={index}
          onClick={() => {
            const item = list.current?.querySelectorAll<HTMLLIElement>('[data-stage]')[index];
            item?.scrollIntoView({ block: 'start' });
            item?.focus({ preventScroll: true });
          }}
        >
          <span>{String(index + 1).padStart(2, '0')}</span>
          {stageTitle(stage)}
        </button>
      ))}
    </S.Index>
  );
}

type RowProps = {
  stage: Stage;
  next?: Stage;
  tasks: Task[];
  index: number;
  selected?: number;
  edit: (group: number) => void;
  preview: (task: number) => void;
};

function StageRow({ stage, tasks, next, index, selected, edit, preview }: RowProps) {
  const name = stage.name || 'Unnamed stage';
  const current = selected !== undefined;
  const row = useRef<HTMLLIElement>(null);
  const [expanded, toggle] = useState(false);
  const outputs = Outputs.publications(stage, tasks);
  const count = stage.groups.length;
  const context = stage.groups[0]?.context ?? 'project';
  const sharedContext =
    count > 0 && stage.groups.every((group) => (group.context ?? 'project') === context);
  useLayoutEffect(() => {
    if (current) row.current?.scrollIntoView({ block: 'nearest' });
  }, [current]);
  return (
    <S.Row ref={row} tabIndex={-1} data-stage={index} data-selected={current}>
      <S.Number>{String(index + 1).padStart(2, '0')}</S.Number>
      <S.Header>
        <S.Title>
          <h3>{stageTitle(stage)}</h3>
          <code>{name}</code>
          {count > 1 && <small>{strategy(stage)}</small>}
          {sharedContext && <ContextLabel context={context} />}
          {stage.when === policyChanged && <small>If policy changed</small>}
        </S.Title>
        <S.Controls>
          <button
            aria-label={'Preview instructions for ' + name}
            onClick={() => {
              preview(0);
            }}
          >
            <VisibilityOutlined /> Preview
          </button>
          <Outputs.Toggle {...{ stage, outputs, expanded, toggle }} />
          <button
            aria-label={'Edit stage ' + name}
            title="Edit stage"
            aria-expanded={current}
            onClick={() => {
              edit(0);
            }}
          >
            <EditOutlined />
            <span>Edit</span>
          </button>
        </S.Controls>
        <p>{stagePurpose(stage) || 'Add a description or a group objective.'}</p>
      </S.Header>
      <S.Groups>
        {stage.groups.map((_, i) => (
          <GroupCard
            key={i}
            {...{ stage, tasks, selected, edit, preview, sharedContext }}
            index={i}
          />
        ))}
        {!count && (
          <Button
            onClick={() => {
              edit(0);
            }}
          >
            + Add group
          </Button>
        )}
      </S.Groups>
      {expanded && (
        <Outputs.Details
          {...{ stage, outputs, next }}
          preview={() => {
            preview(coordinatorPosition(stage));
          }}
        />
      )}
    </S.Row>
  );
}

const contextIcons = {
  project: FolderOutlined,
  blind: VisibilityOffOutlined,
  report: NotesOutlined,
};

function ContextLabel({ context }: { context: keyof typeof contextLabels }) {
  const Icon = contextIcons[context];
  return (
    <S.Context title={contextDescriptions[context]}>
      <Icon />
      {contextLabels[context]}
    </S.Context>
  );
}

function GroupCard({
  stage,
  tasks,
  index,
  selected,
  edit,
  preview,
  sharedContext,
}: Omit<RowProps, 'next'> & { sharedContext: boolean }) {
  const group = stage.groups[index];
  if (!group) return null;
  const context = group.context ?? 'project';
  const offset = stage.groups.slice(0, index).reduce((n, g) => n + g.tasks.length, 0);
  return (
    <S.Group data-active={selected === index} data-context={context}>
      <button
        title={'Edit group · ' + group.objective}
        aria-label={`Edit group ${groupTitle(group)} in ${stage.name}`}
        onClick={() => {
          edit(index);
        }}
      >
        <b>{readableName(groupTitle(group))}</b>
        {!sharedContext && <ContextLabel context={context} />}
      </button>
      <ol>
        {group.tasks.map((ref, i) => {
          const id = taskId(ref);
          const task = tasks.find((task) => task.id === id);
          const label = task ? taskTitle(task) : id;
          return (
            <li key={i}>
              <button
                title={id + (task ? ' · ' + task.description : '')}
                aria-label={`Preview ${typeof ref === 'string' ? label : localName(ref)} in ${groupTitle(group)} of ${stage.name}`}
                onClick={() => {
                  preview(offset + i);
                }}
              >
                {group.tasks.length > 1 && <span>{i + 1}</span>}
                {label}
                {typeof ref !== 'string' && <small>{localName(ref)}</small>}
              </button>
            </li>
          );
        })}
      </ol>
      {!group.tasks.length && (
        <Button
          onClick={() => {
            edit(index);
          }}
        >
          + Add task
        </Button>
      )}
    </S.Group>
  );
}
