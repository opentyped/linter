import Category from '@mui/icons-material/CategoryOutlined';
import Note from '@mui/icons-material/StickyNote2Outlined';
import Warning from '@mui/icons-material/WarningAmberOutlined';
import { Fragment, type ReactNode, useMemo, useState } from 'react';
import { Link } from 'react-router';

import { Canvas } from '@/_components/design/canvas';
import { graphPath } from '@/api/routes';

import { MapFrame } from './cards';
import { Frames } from './containers/frames';
import { layouts, type Network, route } from './layout';
import { evidenceWarning, kind, tone, type View, wording } from './model';

type State = { view: View; focus: string };
type Connections = Network['edges'][number];

function Edge({ edge, view, focus }: State & { edge: Connections }) {
  const { id, claim, text, box, lines, stale, note } = edge;
  const title = [wording(claim), kind(claim, view.graph.prerequisites?.[id])].join(' · ');
  return (
    <Link
      className="relation"
      data-tone={tone(claim)}
      aria-current={id === focus || undefined}
      title={title}
      aria-label={title}
      to={graphPath(view, id)}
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
    </Link>
  );
}

function Node({ node, focus, view }: State & { node: Network['nodes'][number] }) {
  const { id, box, name, detail, type, order, note } = node;
  return (
    <Link
      className="entity"
      data-color={order % 6}
      title={[name, type, detail].filter(Boolean).join(' · ')}
      aria-label={type + ' · ' + name}
      aria-current={id === focus || undefined}
      to={graphPath(view, id)}
      style={{ left: box.x, top: box.y, width: box.width, height: box.height }}
    >
      <small>
        <Category />
        <b>{type}</b>
        {note && <Note titleAccess="Has notes" />}
      </small>
      <strong>
        {name.split(/(?<=[_.])/).map((part, i) => (
          <Fragment key={i}>
            {i > 0 && <wbr />}
            {part}
          </Fragment>
        ))}
      </strong>
      {detail && <span>{detail}</span>}
    </Link>
  );
}

function Drawing({
  network,
  editContainer,
  ...state
}: Omit<Props, 'controls'> & { network: Network }) {
  const [hover, setHover] = useState('');
  const key = hover || state.focus;
  const edges = network.edges.filter((e) => [e.id, e.from, e.to].includes(key));
  const active = new Set(edges.flatMap((e) => [e.from, e.to, e.id]));

  function track(target: EventTarget | null) {
    const link = target instanceof Element ? target.closest('[data-key]') : null;
    setHover(link?.getAttribute('data-key') ?? '');
  }

  return (
    <MapFrame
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
      <Frames frames={network.frames} edit={editContainer} />
      <svg
        aria-hidden="true"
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
              <path
                fill={id === 'active' ? 'var(--accent)' : 'var(--wire)'}
                d="M0 0 L10 5 L0 10 Z"
              />
            </marker>
          ))}
        </defs>
        {network.edges.map(({ id, box }) => (
          <path
            key={id}
            d={route(box.points)}
            data-active={active.has(id)}
            markerEnd={'url(#arrow-' + (active.has(id) ? 'active' : 'rest') + ')'}
          />
        ))}
      </svg>
      {network.edges.map((edge) => (
        <div key={edge.id} data-key={edge.id} data-active={active.has(edge.id)}>
          <Edge {...state} edge={edge} />
        </div>
      ))}
      {network.nodes.map((node) => (
        <div key={node.id} data-key={node.id} data-active={active.has(node.id)}>
          <Node {...state} node={node} />
        </div>
      ))}
    </MapFrame>
  );
}

type Props = {
  view: View;
  focus: string;
  controls: ReactNode;
  editContainer?: (name: string) => void;
};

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
