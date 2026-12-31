import Branch from '@mui/icons-material/CallSplitRounded';
import End from '@mui/icons-material/FlagOutlined';
import Start from '@mui/icons-material/PlayArrowRounded';
import Note from '@mui/icons-material/StickyNote2Outlined';
import Step from '@mui/icons-material/SubdirectoryArrowRightRounded';
import { Link, useNavigate } from 'react-router';

import { Canvas } from '@/_components/design/canvas';
import type { Schema } from '@/api/http';
import { flowPath } from '@/api/routes';

import {
  arrange,
  connector,
  type Diagram,
  type FlowNode,
  type FlowView,
  nodeWidth,
  type Transition,
} from './layout';
import { MapArea } from './styles';

type Props = {
  selected?: FlowNode;
  view: FlowView;
  trace?: Schema['FlowTrace'];
  visit: number;
};

function Wire({
  from,
  edge,
  active,
  taken,
}: {
  from: FlowNode;
  edge: Transition;
  active: boolean;
  taken: boolean;
}) {
  const { x, y, target, bottom, path } = connector(from, edge);
  const label = edge.loop ? [edge.label, 'Loop'].filter(Boolean).join(' · ') : edge.label;
  const width = (label?.length ?? 0) * 6 + 16;
  return (
    <g data-loop={edge.loop} data-taken={taken} data-active={active}>
      <path
        d={path}
        fill="none"
        stroke="currentColor"
        strokeDasharray={edge.loop ? '5 4' : undefined}
      />
      <path d={`M${target - 4} ${bottom - 1} h8 l-4 7 Z`} fill="currentColor" />
      {label && (
        <g transform={`translate(${x} ${y + 13})`}>
          <rect x={-width / 2} y="-9" width={width} height="18" rx="5" fill="var(--plane)" />
          <text y="4" textAnchor="middle">
            {label}
          </text>
        </g>
      )}
    </g>
  );
}

function Tile({
  view,
  node,
  selected,
  count,
}: {
  view: FlowView;
  node: FlowNode;
  selected: boolean;
  count?: number;
}) {
  const {
    id,
    x,
    y,
    height,
    step: {
      exit,
      node: { graph, entity },
    },
  } = node;
  const first = id === view.definition.start;
  const graphNode = view.nodes[id];
  const caption = graphNode ? `${graph} · ${graphNode.kind}` : graph;
  const noted = view.notes.some(
    ({ target }) => 'step' in target && target.step.flow === view.name && target.step.step === id,
  );
  const kind = 'branch' in exit ? 'branch' : 'end' in exit ? 'end' : 'next';
  const Icon = first ? Start : { branch: Branch, end: End, next: Step }[kind];
  return (
    <Link
      to={flowPath(view.name, id)}
      aria-current={selected ? 'step' : undefined}
      className="node"
      data-kind={kind}
      data-visited={!!count}
      style={{ left: x - nodeWidth / 2, top: y, width: nodeWidth, height }}
      title={`${id} · ${entity} · ${caption}`}
    >
      <div>
        <Icon />
        <strong>{id}</strong>
        {noted && <Note titleAccess="Has notes" />}
        {first && <small>Entry</small>}
        {!!count && <span className="count">{count}×</span>}
      </div>
      <span>
        <span>{entity}</span>
        <span>{caption}</span>
      </span>
      {'branch' in exit && <code>{exit.branch.test}</code>}
      {'end' in exit && <b>End · {exit.end}</b>}
    </Link>
  );
}

function Drawing({ chart, selected, view, trace, visit }: Props & { chart: Diagram }) {
  const visits = Map.groupBy(trace?.frames ?? [], (frame) => frame.step);
  const frame = trace?.frames[visit];
  return (
    <>
      <svg width={chart.width} height={chart.height} aria-hidden="true">
        {chart.nodes.map((node) =>
          node.exits.map((edge) => (
            <Wire
              key={JSON.stringify([node.id, edge.label])}
              from={node}
              edge={edge}
              taken={visits.get(node.id)?.some((item) => item.next === edge.to.id) ?? false}
              active={node.id === selected?.id && (!frame || frame.next === edge.to.id)}
            />
          )),
        )}
      </svg>
      {chart.nodes.map((node) => (
        <Tile
          key={node.id}
          view={view}
          node={node}
          selected={node.id === selected?.id}
          count={visits.get(node.id)?.length}
        />
      ))}
    </>
  );
}

export function FlowMap({ nodes, ...props }: Props & { nodes: FlowNode[] }) {
  const { view, selected } = props;
  const navigate = useNavigate();
  return (
    <MapArea>
      <Canvas
        label="Flow diagram"
        selected={selected?.id}
        controls={
          <select
            aria-label="Jump to step"
            value={selected?.id ?? ''}
            onChange={(event) => {
              void navigate(flowPath(view.name, event.target.value));
            }}
          >
            <option value="" disabled>
              Jump to step
            </option>
            {nodes.map(({ id }) => (
              <option key={id}>{id}</option>
            ))}
          </select>
        }
      >
        {(width, height) => {
          const chart = arrange(view.definition, { width, height });
          return {
            width: chart.width,
            height: chart.height,
            content: <Drawing {...props} chart={chart} />,
          };
        }}
      </Canvas>
    </MapArea>
  );
}
