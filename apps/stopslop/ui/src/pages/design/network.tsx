import Category from '@mui/icons-material/CategoryOutlined';
import Note from '@mui/icons-material/StickyNote2Outlined';
import Warning from '@mui/icons-material/WarningAmberOutlined';
import { Fragment, memo, type ReactNode, useMemo, useState } from 'react';

import { Canvas } from '@/_components/design/canvas';
import { graphLink } from '@/api/routes';

import { MapFrame } from './cards';
import { Frames } from './containers/frames';
import { dense, gridLayout } from './containers/grid';
import { highlights } from './highlights';
import { type Diagram, diagrams, recordsFor, route } from './layout';
import { evidenceWarning, kind, tone, type View, wording } from './model';

type State = { view: View; focus: string };
type Network = ReturnType<ReturnType<typeof layouts>>;

function Edge({ edge, view, focus }: State & { edge: Diagram['edges'][number] }) {
  const { id, claim, text, box, lines, stale, note } = edge;
  const title = [wording(claim), kind(claim, view.graph.prerequisites?.[id])].join(' · ');
  return (
    <a
      className="relation"
      data-tone={tone(claim)}
      aria-current={id === focus || undefined}
      title={title}
      aria-label={title}
      href={graphLink(view, id)}
      style={{ left: box.x, top: box.y, maxWidth: box.width }}
    >
      {stale && <Warning titleAccess={evidenceWarning} />}
      {note && <Note titleAccess="Has notes" />}
      <span>
        {text}
        {lines.map((line, index) => (
          <small key={index}>{line}</small>
        ))}
      </span>
    </a>
  );
}

const Node = memo(function Node({
  node,
  current,
  view,
  label,
  dense,
  active,
}: {
  view: View;
  node: Network['nodes'][number];
  label?: string;
  current: boolean;
  dense: boolean;
  active: boolean;
}) {
  const { id, box, name, detail, type, order, note } = node;
  return (
    <div data-key={id} data-active={active}>
      <a
        className="entity"
        data-color={order % 6}
        title={[name, type, detail].filter(Boolean).join(' · ')}
        aria-label={type + ' · ' + name}
        aria-current={current || undefined}
        href={graphLink(view, id)}
        style={{ left: box.x, top: box.y, width: box.width, height: box.height }}
      >
        {(!dense || note) && (
          <small>
            {!dense && (
              <>
                <Category />
                <b>{type}</b>
              </>
            )}
            {note && <Note titleAccess="Has notes" />}
          </small>
        )}
        <strong>
          {name.split(/(?<=[_.])/).map((part, i) => (
            <Fragment key={i}>
              {i > 0 && <wbr />}
              {part}
            </Fragment>
          ))}
        </strong>
        {label && <em>{label}</em>}
        {!dense && detail && <span>{detail}</span>}
      </a>
    </div>
  );
});

type WireProps = {
  edge: Network['edges'][number];
  current: boolean;
  active: boolean;
  view: View;
};

const Wire = memo(function Wire({ edge, active, current, view }: WireProps) {
  const marker = active ? 'url(#arrow-active)' : 'url(#arrow-rest)';
  if ('box' in edge)
    return <path d={route(edge.box.points)} data-active={active} markerEnd={marker} />;
  const title = wording(edge.claim);
  return (
    <a
      href={graphLink(view, edge.id)}
      data-key={edge.id}
      data-active={active}
      aria-current={current || undefined}
      aria-label={title}
    >
      <title>{title}</title>
      <path d={edge.path} markerEnd={marker} />
    </a>
  );
});

function Wires({
  network,
  active,
  view,
  focus,
}: State & { network: Network; active: Set<string> }) {
  const wires = useMemo(
    () =>
      highlights<WireProps['edge']>(network.edges, (edge, props) => (
        <Wire key={edge.id} edge={edge} view={view} {...props} />
      )),
    [network.edges, view],
  );
  return (
    <svg
      aria-hidden={'dense' in network ? undefined : true}
      style={{ position: 'relative' }}
      width={network.width}
      height={network.height}
    >
      <defs>
        {['rest', 'active'].map((id) => (
          <marker
            key={id}
            id={'arrow-' + id}
            viewBox="0 0 10 10"
            refX="10"
            refY="5"
            markerWidth="7"
            markerHeight="7"
            orient="auto-start-reverse"
          >
            <path fill={id === 'active' ? 'var(--accent)' : 'var(--wire)'} d="M0 0 L10 5 L0 10 Z" />
          </marker>
        ))}
      </defs>
      {wires(focus, active)}
    </svg>
  );
}

const Drawing = memo(function Drawing({
  network,
  editContainer,
  view,
  focus,
}: Omit<Props, 'controls'> & { network: Network }) {
  const [hover, setHover] = useState('');
  const key = hover || focus;
  const edges = key
    ? network.edges.filter((e) => e.id === key || e.from === key || e.to === key)
    : [];
  const active = new Set(edges.flatMap((e) => [e.from, e.to, e.id]));
  const dense = 'dense' in network;
  const labels = new Map<string, string>();
  const neighbors = Map.groupBy(edges, (edge) => (edge.to === key ? edge.from : edge.to));
  for (const [id, links] of neighbors) {
    const [first] = links;
    if (!first) continue;
    const { from, text } = first;
    const direction = from === id ? '← ' : '→ ';
    const extra = links.length > 1 ? ' +' + String(links.length - 1) : '';
    labels.set(id, direction + text + extra);
  }

  const nodes = useMemo(
    () =>
      highlights(network.nodes, (node, props, label?: string) => (
        <Node key={node.id} node={node} view={view} dense={dense} label={label} {...props} />
      )),
    [network.nodes, dense, view],
  );

  function track(target: EventTarget | null) {
    const link = target instanceof Element ? target.closest('[data-key]') : null;
    setHover(link?.getAttribute('data-key') ?? '');
  }

  return (
    <MapFrame
      data-dense={dense}
      data-tracing={!!active.size}
      data-compact={network.compact}
      onMouseOver={(e) => {
        track(e.target);
      }}
      onMouseLeave={() => {
        setHover('');
      }}
      onFocus={(e) => {
        track(e.target);
      }}
      onBlur={() => {
        setHover('');
      }}
    >
      <Frames view={view} frames={network.frames} edit={editContainer} />
      <Wires view={view} focus={focus} network={network} active={active} />
      {!dense &&
        network.edges.map(
          (edge) =>
            'box' in edge && (
              <div key={edge.id} data-key={edge.id} data-active={active.has(edge.id)}>
                <Edge view={view} focus={focus} edge={edge} />
              </div>
            ),
        )}
      {nodes(focus, active, labels)}
    </MapFrame>
  );
});

type Props = State & {
  controls: ReactNode;
  editContainer?: (name: string) => void;
};

function layouts(view: View) {
  const records = recordsFor(view);
  return dense(records) ? gridLayout(records) : diagrams(records);
}

export function EntityMap({ view, focus, controls, editContainer }: Props) {
  const layout = useMemo(() => layouts(view), [view]);
  return (
    <Canvas label={view.graph_name} selected={focus} controls={controls}>
      {(width, height) => {
        const network = layout(width, height);
        return {
          padding: network.frames.length ? 24 : 0,
          width: network.width,
          height: network.height,
          content: <Drawing {...{ network, view, focus, editContainer }} />,
        };
      }}
    </Canvas>
  );
}
