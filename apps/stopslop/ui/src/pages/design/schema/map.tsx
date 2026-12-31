import { type ReactNode, useMemo, useState } from 'react';
import { Link } from 'react-router';

import { Canvas } from '@/_components/design/canvas';
import { graphPath } from '@/api/routes';

import { Arrow } from '../arrow';
import { Frames } from '../containers/frames';
import type { View } from '../model';
import { type Group, schemaLayout } from './layout';
import { Diagram, Legend } from './styles';

type Props = {
  view: View;
  focus: string;
  controls: ReactNode;
  editContainer?: (name: string) => void;
};

function Fields({ card, active }: { card: Group['cards'][number]; active: Group['links'] }) {
  const { id, name, summary, rows, header } = card;
  return (
    <>
      <strong style={{ height: header }}>{name}</strong>
      {rows.map(({ key, pk, fk, join, title }) => (
        <span
          key={key}
          title={title}
          data-active={active.some(
            (edge) =>
              (edge.from === id && edge.columns.includes(key)) ||
              (edge.to === id && edge.target.includes(key)),
          )}
        >
          {(pk || fk || join) && (
            <small>
              {pk && <b className="pk">PK</b>}
              {fk && <b>FK</b>}
              {join && <b className="join">JOIN</b>}
            </small>
          )}
          <code title={title}>{key}</code>
        </span>
      ))}
      <em>{summary}</em>
    </>
  );
}

function useConnections({ group, focus, view }: { group: Group; focus: string; view: View }) {
  const [hover, setHover] = useState('');
  const key = focus || hover;
  const active = group.links.filter(({ id, from, to }) => id === key || from === key || to === key);
  const related = new Set(active.flatMap(({ id, from, to }) => [id, from, to]));

  function link(id: string) {
    const enter = () => {
      setHover(id);
    };
    const leave = () => {
      setHover('');
    };
    return {
      to: graphPath(view, id),
      'data-active': related.has(id),
      onMouseEnter: enter,
      onMouseLeave: leave,
      onFocus: enter,
      onBlur: leave,
    };
  }

  return { active, link };
}

function Drawing({
  group,
  view,
  focus,
  editContainer,
}: Omit<Props, 'controls'> & { group: Group }) {
  const { active, link } = useConnections({ group, view, focus });
  return (
    <Diagram style={{ width: group.width, height: group.height }}>
      <Frames frames={group.frames} edit={editContainer} tables />
      <svg width={group.width} style={{ position: 'relative' }} height={group.height}>
        {group.links.map(({ id, title, match, path, text, width, center }) => (
          <Link
            className="relation"
            key={id}
            aria-current={id === focus || undefined}
            {...link(id)}
            data-match={match}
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
          </Link>
        ))}
      </svg>
      {group.cards.map((card) => {
        const { id, name, description, box } = card;
        return (
          <Link
            key={id}
            className="entity"
            aria-current={id === focus || undefined}
            {...link(id)}
            title={name + ' · ' + description}
            aria-label={'Table · ' + name}
            aria-description={description}
            style={{ left: box.x, top: box.y, width: box.width, height: box.height }}
          >
            <Fields {...{ card, active }} />
          </Link>
        );
      })}
    </Diagram>
  );
}

export function SchemaMap({ view, focus, controls, editContainer }: Props) {
  const layout = useMemo(() => schemaLayout(view), [view]);
  return (
    <Canvas
      label={view.graph_name}
      selected={focus}
      controls={
        <>
          {controls}
          <Legend aria-label="Schema legend">
            <b>PK</b> Primary key
            <i /> Foreign key
            <i className="join" /> App join
          </Legend>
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
                <Drawing key={group.cards[0]?.id} {...{ group, view, focus, editContainer }} />
              ))}
            </div>
          ),
        };
      }}
    </Canvas>
  );
}
