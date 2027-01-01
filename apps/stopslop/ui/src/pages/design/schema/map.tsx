import { Fragment, memo, type ReactNode, useMemo, useState } from 'react';

import { Canvas } from '@/_components/design/canvas';
import { graphLink } from '@/api/routes';

import { Arrow } from '../arrow';
import { Frames } from '../containers/frames';
import type { View } from '../model';
import { type Group, schemaLayout } from './layout';
import type { Display } from './model';
import { Diagram, Legend } from './styles';

type Props = {
  view: View;
  display: Display;
  focus: string;
  controls: ReactNode;
  editContainer?: (name: string) => void;
};

function Badges({
  labels,
  primary,
}: Pick<Group['cards'][number]['rows'][number], 'labels' | 'primary'>) {
  if (!labels.length) return null;
  return (
    <small>
      {labels.map(({ label, dashed }, i) => (
        <b key={i} className={primary && i === 0 ? 'primary' : dashed ? 'dashed' : ''}>
          {label}
        </b>
      ))}
    </small>
  );
}

type LinkProps = {
  view: View;
  current: boolean;
  active: boolean;
  setHover: (id: string) => void;
};

function linkProps(id: string, { view, active, setHover }: LinkProps) {
  const enter = () => {
    setHover(id);
  };
  const leave = () => {
    setHover('');
  };
  return {
    href: graphLink(view, id),
    'data-active': active,
    onMouseEnter: enter,
    onMouseLeave: leave,
    onFocus: enter,
    onBlur: leave,
  };
}

const Wire = memo(function Wire({ edge, ...props }: LinkProps & { edge: Group['links'][number] }) {
  const { id, title, dashed, path, text, width, center } = edge;
  return (
    <a
      className="relation"
      {...linkProps(id, props)}
      aria-current={props.current || undefined}
      data-dashed={dashed}
      aria-label={title}
    >
      <title>{title}</title>
      <Arrow path={path} hitWidth={20} />
      {text && center && (
        <g transform={`translate(${center.x} ${center.y})`}>
          <rect x={-width / 2} y="-10" width={width} height="20" rx="4" />
          <text textAnchor="middle" y="4">
            {text}
          </text>
        </g>
      )}
    </a>
  );
});

type CardProps = LinkProps & {
  card: Group['cards'][number];
  label: string;
  fields?: Set<string>;
};

const CardLink = memo(function CardLink({ card, label, fields, ...props }: CardProps) {
  const { id, name, description, box, summary, rows, header } = card;
  return (
    <a
      className="entity"
      {...linkProps(id, props)}
      aria-current={props.current || undefined}
      title={[name, description].filter(Boolean).join(' · ')}
      aria-label={label + ' · ' + name}
      aria-description={description}
      style={{ left: box.x, top: box.y, width: box.width, height: box.height }}
    >
      <strong style={{ height: header }}>{name}</strong>
      {rows.map(({ key, primary, labels, title }) => (
        <span key={key} title={title} data-active={fields?.has(key) ?? false}>
          <Badges labels={labels} primary={primary} />
          <code title={title}>{key}</code>
        </span>
      ))}
      {summary && <em>{summary}</em>}
    </a>
  );
});

function connections(links: Group['links'], key: string) {
  const related = new Set<string>();
  const fields = new Map<string, Set<string>>();

  function highlight(id: string, keys: string[]) {
    related.add(id);
    if (!keys.length) return;
    const rows = fields.get(id) ?? new Set<string>();
    for (const name of keys) rows.add(name);
    fields.set(id, rows);
  }

  for (const { id, from, to, source, target } of links) {
    if (id !== key && from !== key && to !== key) continue;
    related.add(id);
    highlight(from, source);
    highlight(to, target);
  }
  return { related, fields };
}

function Drawing({
  group,
  display,
  view,
  focus,
  editContainer,
}: Omit<Props, 'controls'> & { group: Group }) {
  const [hover, setHover] = useState('');
  const key = focus || hover;
  const { related, fields } = useMemo(() => connections(group.links, key), [group.links, key]);
  return (
    <Diagram
      data-dense={group.dense}
      data-tracing={!!related.size}
      style={{ width: group.width, height: group.height }}
    >
      <Frames view={view} frames={group.frames} edit={editContainer} card={display.card} />
      <svg width={group.width} style={{ position: 'relative' }} height={group.height}>
        {group.links.map((edge) => (
          <Wire
            key={edge.id}
            edge={edge}
            view={view}
            current={edge.id === focus}
            active={related.has(edge.id)}
            setHover={setHover}
          />
        ))}
      </svg>
      {group.cards.map((card) => (
        <CardLink
          key={card.id}
          card={card}
          label={display.card}
          view={view}
          current={card.id === focus}
          active={related.has(card.id)}
          fields={fields.get(card.id)}
          setHover={setHover}
        />
      ))}
    </Diagram>
  );
}

function DiagramLegend({ display }: { display: Display }) {
  const links = Object.entries(display.links ?? {}).sort(
    ([, a], [, b]) => Number(a.dashed ?? false) - Number(b.dashed ?? false),
  );
  if (!display.rows?.key && !links.length) return null;
  return (
    <Legend aria-label={display.title + ' legend'}>
      {display.rows?.key && (
        <>
          <b>PK</b> Primary key
        </>
      )}
      {links.map(([verb, style]) => (
        <Fragment key={verb}>
          <i className={style.dashed ? 'dashed' : ''} /> {style.label}
        </Fragment>
      ))}
    </Legend>
  );
}

export function CardDiagram({ view, display, focus, controls, editContainer }: Props) {
  const layout = useMemo(() => schemaLayout(view, display), [view, display]);
  return (
    <Canvas
      label={view.graph_name}
      selected={focus}
      controls={
        <>
          {controls}
          <DiagramLegend display={display} />
        </>
      }
    >
      {(width, height) => {
        const { groups, vertical, ...size } = layout(width, height);
        return {
          ...size,
          padding: groups.some((g) => g.frames.length) ? 12 : 0,
          content: (
            <div
              style={{
                ...size,
                display: 'flex',
                flexWrap: 'wrap',
                flexDirection: vertical ? 'column' : 'row',
                justifyContent: 'center',
                alignItems: 'center',
              }}
            >
              {groups.map((group) => (
                <Drawing
                  key={group.cards[0]?.id}
                  {...{ group, view, display, focus, editContainer }}
                />
              ))}
            </div>
          ),
        };
      }}
    </Canvas>
  );
}
