import '@xyflow/react/dist/style.css';

import { Button, Checkbox, FormControlLabel, FormHelperText, TextField } from '@mui/material';
import {
  Background,
  Controls,
  Handle,
  MarkerType,
  type Node,
  type NodeProps,
  Position,
  ReactFlow,
  type ReactFlowInstance,
} from '@xyflow/react';
import { useMemo, useRef, useState } from 'react';

import { Instructions, type Selection } from './instructions';
import { nameLimit, parallelTasks, part, type Step, type Task, type Workflow } from './model';
import { catalogOptions, TaskPicker } from './picker';
import * as S from './styles';
import { consolidation } from './task';

type Action = -1 | 0 | 1;

function rearrange<T>(list: T[], index: number, action: Action) {
  const next = list.slice();
  const removed = next.splice(index, 1);
  if (action) next.splice(index + action, 0, ...removed);
  return next;
}

type OrderProps = {
  index: number;
  count: number;
  name: string;
  stage?: boolean;
  act: (action: Action) => void;
};

function Order({ index, count, name, stage, act }: OrderProps) {
  return (
    <S.Order className="nodrag">
      <button
        disabled={!index}
        title={'Move earlier: ' + name}
        onClick={() => {
          act(-1);
        }}
      >
        {stage ? '←' : '↑'}
      </button>
      <button
        disabled={index === count - 1}
        title={'Move later: ' + name}
        onClick={() => {
          act(1);
        }}
      >
        {stage ? '→' : '↓'}
      </button>
      <button
        title={'Remove ' + name}
        onClick={() => {
          act(0);
        }}
      >
        ×
      </button>
    </S.Order>
  );
}

type Stage = Node<
  {
    step: Step;
    tasks: ReturnType<typeof stageTasks>;
    index: number;
    count: number;
    preview: (task?: number) => void;
    update: (step: Step) => void;
    act: (action: Action) => void;
  },
  'stage'
>;

function StageCard({ data }: NodeProps<Stage>) {
  const { step, index, count, update, act, preview } = data;
  return (
    <S.Card role="group" aria-label={`Stage ${index + 1} ${step.name}`}>
      {index > 0 && <Handle type="target" position={Position.Left} />}
      <S.CardBar>
        <S.ViewStage
          type="button"
          className="nodrag"
          aria-label={'View instructions for stage ' + String(index + 1) + ' ' + step.name}
          onClick={() => {
            preview();
          }}
        >
          <strong>Stage {index + 1}</strong>
          <span>View instructions</span>
        </S.ViewStage>
        <Order stage name={'stage ' + String(index + 1)} {...{ count, index, act }} />
      </S.CardBar>
      <TextField
        fullWidth
        className="nodrag"
        label="Stage name"
        value={step.name}
        error={!!step.name && (!part.test(step.name) || step.name.length > nameLimit)}
        onChange={(e) => {
          update({ ...step, name: e.target.value });
        }}
      />
      <TaskQueue {...data} />
      {index < count - 1 && <Handle type="source" position={Position.Right} />}
    </S.Card>
  );
}

function stageTasks(workflow: string, tasks: Task[]) {
  return {
    ordered: catalogOptions(tasks.filter((task) => task.id !== consolidation)),
    parallel: catalogOptions(parallelTasks(workflow, tasks)),
  };
}

function TaskQueue({ step, tasks, update, preview }: Stage['data']) {
  const ordered = step.tasks.find((id) => !tasks.parallel.summaries.has(id));
  return (
    <>
      <FormControlLabel
        className="nodrag"
        label="Run in parallel"
        disabled={!step.parallel && (!step.tasks.length || !!ordered)}
        control={
          <Checkbox
            size="small"
            checked={!!step.parallel}
            onChange={(_, checked) => {
              update({ ...step, parallel: checked || undefined });
            }}
          />
        }
      />
      <FormHelperText error={step.parallel && !!ordered} sx={{ overflowWrap: 'anywhere' }}>
        {ordered
          ? `${ordered} requires an ordered stage.`
          : 'Only independent, delegated read-only tasks can run in parallel.'}
      </FormHelperText>
      <S.Queue className="nowheel">
        {step.tasks.map((name, i) => (
          <S.Row key={i}>
            <span>{i + 1}</span>
            <S.ViewTask
              type="button"
              className="nodrag"
              title={tasks.ordered.summaries.get(name) ?? 'Missing task'}
              aria-label={'View instructions for ' + name + ' (task ' + String(i + 1) + ')'}
              onClick={() => {
                preview(i);
              }}
            >
              {name}
            </S.ViewTask>
            <Order
              name={name}
              index={i}
              count={step.tasks.length}
              act={(action) => {
                update({ ...step, tasks: rearrange(step.tasks, i, action) });
              }}
            />
          </S.Row>
        ))}
      </S.Queue>
      <TaskPicker
        choices={step.parallel ? tasks.parallel : tasks.ordered}
        add={(id) => {
          update({ ...step, tasks: [...step.tasks, id] });
        }}
      />
    </>
  );
}

const types = { stage: StageCard };
const pitch = 326;
type Props = { workflow: Workflow; tasks: Task[]; change: (steps: Step[]) => void };

export function Graph({ workflow, tasks, change }: Props) {
  const { id, steps } = workflow;
  const choices = useMemo(() => stageTasks(id, tasks), [id, tasks]);
  const [preview, show] = useState<Selection>();
  const flow = useRef<ReactFlowInstance<Stage> | null>(null);
  const nodes: Stage[] = steps.map((step, index) => ({
    id: String(index),
    type: 'stage',
    style: { pointerEvents: 'auto' },
    position: { x: index * pitch, y: 0 },
    data: {
      step,
      tasks: choices,
      index,
      count: steps.length,
      preview: (task = 0) => {
        show({ stage: step.name, index, task });
      },
      update: (next) => {
        change(steps.with(index, next));
      },
      act: (action) => {
        if (action === 0 && step.tasks.length && !confirm('Remove this stage and its task list?'))
          return;
        change(rearrange(steps, index, action));
      },
    },
  }));
  const add = () => {
    change([...steps, { name: '', tasks: [] }]);
    void flow.current?.setViewport(
      { x: 24 - steps.length * pitch, y: 24, zoom: 1 },
      { duration: 200 },
    );
  };
  return (
    <>
      <S.Bar>
        <strong>
          {steps.length} stages · {steps.flatMap((s) => s.tasks).length} tasks
        </strong>
        <small>Each stage ends with a coordinator summary.</small>
        <Button onClick={add}>+ Add stage</Button>
      </S.Bar>
      <S.Flow>
        <ReactFlow<Stage>
          nodes={nodes}
          nodeTypes={types}
          edges={connections(nodes)}
          nodesDraggable={false}
          nodesConnectable={false}
          elementsSelectable={false}
          onInit={(instance) => {
            flow.current = instance;
          }}
          defaultViewport={{ x: 24, y: 24, zoom: 1 }}
          minZoom={0.15}
          maxZoom={1.5}
          panOnScroll
          zoomOnDoubleClick={false}
        >
          <Background gap={18} color="var(--edge)" />
          <Controls showInteractive={false} />
        </ReactFlow>
      </S.Flow>
      {preview && (
        <Instructions
          workflow={workflow}
          selection={preview}
          close={() => {
            show(undefined);
          }}
        />
      )}
    </>
  );
}

function connections(nodes: Stage[]) {
  return nodes.slice(1).map(({ id }, i) => ({
    id: 'edge-' + id,
    source: String(i),
    target: id,
    markerEnd: { type: MarkerType.ArrowClosed, color: 'var(--focus)' },
    style: { stroke: 'var(--focus)', strokeWidth: 2 },
  }));
}
