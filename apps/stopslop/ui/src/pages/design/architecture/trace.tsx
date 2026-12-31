import Previous from '@mui/icons-material/ChevronLeft';
import Next from '@mui/icons-material/ChevronRight';
import More from '@mui/icons-material/OpenInNewOutlined';
import { type ReactNode, useLayoutEffect, useRef, useState } from 'react';
import { Link } from 'react-router';

import { Canvas } from '@/_components/design/canvas';
import { graphPath } from '@/api/routes';

import { references, type View } from '../model';
import { codeDetails, type Connection, type Item, type Model } from './model';
import { Diagram } from './styles';

type State = { view: View; select: (id: string) => void; focus: string };

function describe({ item, attributes, callers, label, predicate, incoming }: Connection) {
  const purpose = incoming && predicate === 'depend on' ? item.description : attributes.reason;
  const detail = attributes.entry ?? attributes.when ?? purpose ?? item.description;
  const usage = callers.length ? 'Used by ' + callers.join(', ') : undefined;
  const note = attributes.entry && (usage ?? attributes.when);
  const info = [label, attributes.entry, attributes.when, attributes.reason, usage]
    .filter(Boolean)
    .join(' · ');
  const caption = item.properties?.channel;
  return { detail, note, info, caption };
}

function Neighbor({ link, view, select, focus }: State & { link: Connection }) {
  const { item, text, id, label, attributes, stale } = link;
  const { detail, note, info, caption } = describe(link);

  return (
    <article data-kind={item.type}>
      <button
        type="button"
        onClick={() => {
          select(item.id);
        }}
        title={info}
      >
        <small>{typeof caption === 'string' ? caption : item.type}</small>
        <strong>{item.name}</strong>
        {typeof detail === 'string' && <span data-entry={!!attributes.entry}>{detail}</span>}
        {typeof note === 'string' && <small className="usage">{note}</small>}
      </button>
      <Link
        to={graphPath(view, id)}
        aria-current={id === focus || undefined}
        title={info + ' · View evidence'}
        aria-label={'Evidence for ' + label}
      >
        {text} {stale && '· Review'} <More />
      </Link>
    </article>
  );
}

function Side({
  links,
  incoming,
  count,
  ...state
}: State & { links: Connection[]; incoming: boolean; count: number }) {
  const [page, setPage] = useState(0);
  const pages = Math.ceil(links.length / count);
  const start = Math.min(page, pages - 1) * count;
  const cards = links.slice(start, start + count);
  if (!cards.length) return null;
  return (
    <section
      className={incoming ? 'incoming' : 'outgoing'}
      aria-label={incoming ? 'Incoming relationships' : 'Outgoing relationships'}
    >
      {cards.map((link) => (
        <Neighbor key={link.id} {...state} link={link} />
      ))}
      {pages > 1 && (
        <div className="pages">
          <button
            type="button"
            disabled={!page}
            aria-label="Previous relationships"
            onClick={() => {
              setPage(page - 1);
            }}
          >
            <Previous />
          </button>
          {start + 1}–{start + cards.length} of {links.length}
          <button
            type="button"
            disabled={page + 1 >= pages}
            aria-label="Next relationships"
            onClick={() => {
              setPage(page + 1);
            }}
          >
            <Next />
          </button>
        </div>
      )}
    </section>
  );
}

function source(view: View, item: Item) {
  if (item.type !== 'Operation') return;
  const current = references(view, item.id).filter((ref) => ref.status.state === 'current');
  const anchor = (current.find((ref) => ref.anchor.declaration) ?? current[0])?.anchor;
  if (!anchor) return;
  const file = anchor.path.slice(anchor.path.lastIndexOf('/') + 1);
  return anchor.declaration ? file + ' · ' + anchor.declaration : file;
}

function Center({
  view,
  item,
  owners,
  select,
  focus,
}: State & { item: Item; owners: Connection[] }) {
  const props = item.properties ?? {};
  const location = source(view, item);
  return (
    <section className="center">
      <small>{item.area === item.type ? item.type : item.area + ' / ' + item.type}</small>
      <h3>{item.name}</h3>
      {item.description && <p>{item.description}</p>}
      {owners.map(({ item: owner, id }) => (
        <div key={id} className="owner">
          <Link to={graphPath(view, id)} title="Inspect relationship">
            {owner.type}
          </Link>
          <button
            type="button"
            onClick={() => {
              select(owner.id);
            }}
          >
            {owner.name}
            <Next />
          </button>
        </div>
      ))}
      {['channel', 'storage', 'lifetime', 'entry', 'ecosystem', 'layer', 'delivery'].map((key) => {
        const value = props[key];
        return typeof value === 'string' ? (
          <p key={key}>
            <b>{key}</b> {value}
          </p>
        ) : null;
      })}
      {typeof props.requires === 'string' && (
        <p>
          <b>Requires</b> {props.requires}
        </p>
      )}
      {typeof props.failure === 'string' && (
        <p>
          <b>On failure</b> {props.failure}
        </p>
      )}
      <Link
        className="details"
        title={codeDetails}
        to={graphPath(view, item.id)}
        aria-current={focus === item.id || undefined}
      >
        {location ?? codeDetails} <Next />
      </Link>
    </section>
  );
}

function useDiagramSize() {
  const frame = useRef<HTMLDivElement>(null);
  const [height, setHeight] = useState(460);
  useLayoutEffect(() => {
    if (!frame.current) return;
    const observer = new ResizeObserver(([entry]) => {
      if (entry) setHeight(Math.ceil(entry.contentRect.height) + 20);
    });
    observer.observe(frame.current);
    return () => {
      observer.disconnect();
    };
  }, []);
  return { frame, height };
}

export function Trace({
  center,
  model,
  controls,
  ...state
}: State & {
  center: Item;
  model: Model;
  controls: ReactNode;
}) {
  const { frame, height } = useDiagramSize();
  const { owners, incoming, outgoing } = model.neighborhood(center);
  return (
    <Canvas label={state.view.graph_name} selected={state.focus} controls={controls}>
      {(available) => {
        const narrow = available < 740;
        const count = narrow ? 2 : 6;
        const width = narrow
          ? 366
          : 346 + Number(!!incoming.length) * 308 + Number(!!outgoing.length) * 308;
        return {
          width,
          height,
          content: (
            <Diagram ref={frame} data-stacked={narrow} style={{ width }}>
              <Side
                key={'in' + center.id + String(count)}
                {...state}
                count={count}
                incoming
                links={incoming}
              />
              <Center {...state} item={center} owners={owners} />
              <Side
                key={'out' + center.id + String(count)}
                {...state}
                count={count}
                incoming={false}
                links={outgoing}
              />
            </Diagram>
          ),
        };
      }}
    </Canvas>
  );
}
