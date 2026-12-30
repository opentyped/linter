import Branch from '@mui/icons-material/CallSplitRounded';
import End from '@mui/icons-material/FlagOutlined';
import Start from '@mui/icons-material/PlayArrowRounded';
import Note from '@mui/icons-material/StickyNote2Outlined';
import Step from '@mui/icons-material/SubdirectoryArrowRightRounded';
import { Link, useNavigate } from 'react-router';

import { Canvas } from '@/_components/design/canvas';
import type { KnowledgeView, Schema } from '@/api/http';
import { flowPath } from '@/api/routes';

import { connector, type Diagram, type FlowNode, nodeWidth, type Transition } from './layout';
import { MapArea } from './styles';

type Props = {
  chart: Diagram;
  name: string;
  selected?: FlowNode;
  view: KnowledgeView;
  trace?: Schema['FlowTrace'];
  visit: number;
};

function Wire({
  chart,
  from,
  edge,
  active,
  taken,
}: {
  chart: Diagram;
  from: FlowNode;
  edge: Transition;
  active: boolean;
  taken: boolean;
}) {
  const { x, y, target, bottom, path } = connector(chart, from, edge);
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
  name,
  view,
  node,
  selected,
  title,
  first,
  count,
}: {
  name: string;
  view: KnowledgeView;
  node: FlowNode;
  selected: boolean;
  title: string;
  first: boolean;
  count?: number;
}) {
  const {
    id,
    x,
    y,
    height,
    step: { exit },
  } = node;
  const noted = view.notes.some(
    ({ target }) => 'step' in target && target.step.flow === name && target.step.step === id,
  );
  const kind = 'branch' in exit ? 'branch' : 'end' in exit ? 'end' : 'next';
  const Icon = first ? Start : { branch: Branch, end: End, next: Step }[kind];
  return (
    <Link
      to={flowPath(view, name, id)}
      aria-current={selected ? 'step' : undefined}
      className="node"
      data-kind={kind}
      data-visited={!!count}
      style={{ left: x - nodeWidth / 2, top: y, width: nodeWidth, height }}
      title={`${id} · ${title}`}
    >
      <div>
        <Icon />
        <strong>{id}</strong>
        {noted && <Note titleAccess="Has notes" />}
        {first && <small>Entry</small>}
        {!!count && <span className="count">{count}×</span>}
      </div>
      <span>{title}</span>
      {'branch' in exit && <code>{exit.branch.test}</code>}
      {'end' in exit && <b>End · {exit.end}</b>}
    </Link>
  );
}

function Drawing({ chart, name, selected, view, trace, visit }: Props) {
  const visits = Map.groupBy(trace?.frames ?? [], (frame) => frame.step);
  const frame = trace?.frames[visit];
  return (
    <>
      <svg width={chart.width} height={chart.height} aria-hidden="true">
        {chart.nodes.map((node) =>
          node.exits.map((edge) => (
            <Wire
              key={JSON.stringify([node.id, edge.to.id])}
              chart={chart}
              from={node}
              edge={edge}
              taken={visits.get(node.id)?.some((item) => item.next === edge.to.id) ?? false}
              active={node === selected && (!frame || frame.next === edge.to.id)}
            />
          )),
        )}
      </svg>
      {chart.nodes.map((node) => {
        const words = view.graph.assertions[node.step.assertion]?.triple;
        const title = words
          ? `${words.subject} · ${words.predicate} · ${words.object}`
          : 'Missing definition';
        return (
          <Tile
            key={node.id}
            name={name}
            view={view}
            node={node}
            title={title}
            selected={node === selected}
            first={node.rank === 0}
            count={visits.get(node.id)?.length}
          />
        );
      })}
    </>
  );
}

export function FlowMap(props: Props) {
  const { chart, name, view, selected } = props;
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
              void navigate(flowPath(view, name, event.target.value));
            }}
          >
            <option value="" disabled>
              Jump to step
            </option>
            {chart.nodes.map(({ id }) => (
              <option key={id}>{id}</option>
            ))}
          </select>
        }
      >
        {() => ({ width: chart.width, height: chart.height, content: <Drawing {...props} /> })}
      </Canvas>
    </MapArea>
  );
}
