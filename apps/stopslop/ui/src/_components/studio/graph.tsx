import '@xyflow/react/dist/style.css';

import { Autocomplete, Button, TextField } from '@mui/material';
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
import { useRef } from 'react';

import { part, type Step, type Task } from './model';
import * as S from './styles';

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
    tasks: Task[];
    index: number;
    count: number;
    update: (step: Step) => void;
    act: (action: Action) => void;
  },
  'stage'
>;

function StageCard({ data }: { data: Stage['data'] }) {
  const { step, tasks, index, count, update, act } = data;
  return (
    <S.Card>
      {index > 0 && <Handle type="target" position={Position.Left} />}
      <S.CardBar>
        <strong>Stage {index + 1}</strong>
        <Order stage name={'stage ' + String(index + 1)} {...{ count, index, act }} />
      </S.CardBar>
      <TextField
        fullWidth
        className="nodrag"
        label="Stage name"
        value={step.name}
        error={!!step.name && !part.test(step.name)}
        onChange={(e) => {
          update({ ...step, name: e.target.value });
        }}
      />
      <S.Queue className="nowheel">
        {step.tasks.map((name, i) => (
          <S.Row key={i}>
            <span>{i + 1}</span>
            <div title={tasks.find((t) => t.id === name)?.description ?? 'Missing task'}>
              {name}
            </div>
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
      <Autocomplete
        className="nodrag nowheel"
        options={tasks.map((t) => t.id)}
        value={null}
        blurOnSelect
        onChange={(_, id) => {
          if (id) update({ ...step, tasks: [...step.tasks, id] });
        }}
        renderInput={(params) => <TextField {...params} label="Add task" />}
      />
      {index < count - 1 && <Handle type="source" position={Position.Right} />}
    </S.Card>
  );
}

const types = { stage: ({ data }: NodeProps<Stage>) => <StageCard data={data} /> };
const pitch = 326;
type Props = { steps: Step[]; tasks: Task[]; change: (steps: Step[]) => void };

export function Graph({ steps, tasks, change }: Props) {
  const flow = useRef<ReactFlowInstance<Stage> | null>(null);
  const nodes: Stage[] = steps.map((step, index) => ({
    id: String(index),
    type: 'stage',
    style: { pointerEvents: 'auto' },
    position: { x: index * pitch, y: 0 },
    data: {
      step,
      tasks,
      index,
      count: steps.length,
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
  const edges = nodes.slice(1).map(({ id }, i) => ({
    id: 'edge-' + id,
    source: String(i),
    target: id,
    markerEnd: { type: MarkerType.ArrowClosed, color: 'var(--focus)' },
    style: { stroke: 'var(--focus)', strokeWidth: 2 },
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
        <Button onClick={add}>+ Add stage</Button>
      </S.Bar>
      <S.Flow>
        <ReactFlow<Stage>
          nodes={nodes}
          nodeTypes={types}
          edges={edges}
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
    </>
  );
}
