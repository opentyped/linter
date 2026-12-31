import Note from '@mui/icons-material/StickyNote2Outlined';
import Warning from '@mui/icons-material/WarningAmberOutlined';
import { Menu, MenuItem } from '@mui/material';
import { Fragment, type ReactNode, useMemo, useState } from 'react';
import { Link } from 'react-router';

import { Canvas } from '@/_components/design/canvas';
import { graphPath } from '@/api/routes';

import { endpoints, evidenceWarning, kind, type Row, tally, tone, type View } from './model';
import { Column } from './plot';

type Endpoint = ReturnType<typeof endpoints>[number];

function Noun({ node, view, notes, focus }: Pick<Wires, 'node' | 'view' | 'notes' | 'focus'>) {
  const [anchor, setAnchor] = useState<HTMLButtonElement | null>(null);
  const ids = [...node.ids];
  const [id] = ids;
  const marker = ids.some((id) => notes.has(id)) && (
    <Note className="note" titleAccess="Has notes" />
  );
  if (!id) return null;
  if (ids.length === 1) {
    return (
      <Link
        to={graphPath(view, id)}
        aria-current={id === focus || undefined}
        title={`Explore ${view.concepts[id]?.name ?? node.label}`}
      >
        {marker}
        <span>{node.label}</span>
      </Link>
    );
  }
  return (
    <>
      <button
        type="button"
        aria-haspopup="menu"
        aria-expanded={!!anchor}
        onClick={(event) => {
          setAnchor(event.currentTarget);
        }}
      >
        {marker}
        <span>{node.label}</span>
        <small>{ids.length} concepts</small>
      </button>
      <Menu
        anchorEl={anchor}
        open={!!anchor}
        onClose={() => {
          setAnchor(null);
        }}
      >
        {ids.map((key) => {
          const concept = view.concepts[key];
          return (
            <MenuItem
              key={key}
              selected={focus === key}
              component={Link}
              to={graphPath(view, key)}
              onClick={() => {
                setAnchor(null);
              }}
            >
              <span style={{ whiteSpace: 'normal', maxWidth: 320 }}>
                {concept?.name}{' '}
                {notes.has(key) && <Note titleAccess="Has notes" fontSize="small" />}
                <br />
                <small>{concept?.gloss ?? key.slice(0, 10)}</small>
              </span>
            </MenuItem>
          );
        })}
      </Menu>
    </>
  );
}

type Wires = {
  node: Endpoint;
  side: 0 | 2;
  notes: Set<string>;
  active: boolean[];
  focus: string;
  view: View;
};

function Fork({ node, side, active, focus, view, notes }: Wires) {
  const { start, span } = node;
  const gridRow = `${start + 1} / span ${span}`;
  const from = side === 0;
  const mid = 50 * span;
  return (
    <>
      <div
        className="noun"
        data-focus={node.ids.has(focus)}
        style={{ gridRow, gridColumn: from ? 1 : 5 }}
      >
        <Noun {...{ node, view, focus, notes }} />
      </div>
      <svg
        aria-hidden="true"
        style={{ gridRow, gridColumn: from ? 2 : 4 }}
        viewBox={`0 0 100 ${100 * span}`}
        preserveAspectRatio="none"
      >
        {Array.from({ length: span }, (_, i) => {
          const center = 100 * i + 50;
          const a = from ? mid : center;
          const b = from ? center : mid;
          return (
            <g key={i} data-active={active[start + i]}>
              <path d={`M0 ${a} C48 ${a} 52 ${b} 96 ${b}`} />
              <polygon points={`84,${b - 5} 100,${b} 84,${b + 5}`} />
            </g>
          );
        })}
      </svg>
    </>
  );
}

function describe(row: Row, view: View, noted: boolean) {
  const kinds = new Map<string, string | undefined>();
  for (const id of row.members) {
    const claim = view.graph.assertions[id];
    if (claim) kinds.set(kind(claim, view.graph.prerequisites?.[id]), tone(claim));
  }
  const captions = [...kinds.keys()];
  if (row.members.length > 1) captions.unshift(tally(row.members.length, 'claim'));
  const stale = row.members.some((id) => view.stale.includes(id));
  const description =
    [row.labels.join(' → '), ...captions].join(', ') + (noted ? ', has notes' : '');
  const color = kinds.size === 1 ? kinds.values().next().value : undefined;
  const caption = stale || captions[0] !== 'Sourced' ? captions[0] : undefined;
  return { caption, stale, description, color };
}

type VerbProps = { row: Row; index: number; active: boolean; view: View; notes: Set<string> };

function Verb({ row, index, active, view, notes }: VerbProps) {
  const id = row.members.find((key) => notes.has(key)) ?? row.members[0];
  if (!id) return null;
  const noted = notes.has(id);
  const predicate = row.members
    .map((key) => view.terms[key]?.[1])
    .find((key) => key && notes.has(key));
  const { caption, stale, description, color } = describe(row, view, noted);
  return (
    <div className="predicate" style={{ gridRow: index + 1, gridColumn: 3 }}>
      <Link
        className="verb"
        to={graphPath(view, id)}
        title={description}
        aria-label={description}
        data-tone={color}
        aria-current={active ? 'true' : undefined}
      >
        {noted && <Note className="note" titleAccess="Has notes" />}
        <span>{row.labels[1]}</span>
        {caption && (
          <small>
            {stale && <Warning titleAccess={evidenceWarning} />}
            {caption}
          </small>
        )}
      </Link>
      {predicate && (
        <Link
          className="term-note"
          to={graphPath(view, predicate)}
          title={`Notes on the verb “${view.concepts[predicate]?.name ?? row.labels[1]}”`}
        >
          <Note className="note" titleAccess="Verb notes" />
        </Link>
      )}
    </div>
  );
}

type Props = {
  view: View;
  focus: string;
  notes: Set<string>;
  items: Row[];
};

function Relationships({ items, focus, view, notes }: Props) {
  const active = items.map((row) =>
    row.members.some((id) => id === focus || view.terms[id]?.includes(focus)),
  );
  return (
    <Column>
      {([0, 2] as const).map((side) => (
        <Fragment key={side}>
          {endpoints(items, side, view).map((node) => (
            <Fork key={node.start} {...{ node, side, active, focus, view, notes }} />
          ))}
        </Fragment>
      ))}
      {items.map((row, index) => (
        <Verb key={row.members[0]} {...{ row, view, index, notes }} active={!!active[index]} />
      ))}
    </Column>
  );
}

// Prefer breaks between subjects when the whole graph still fits at the same scale.
function partition(items: Row[], columns: number, capacity: number) {
  const sections: Row[][] = [];
  let start = 0;
  for (let left = columns; left > 1; left--) {
    const ideal = start + Math.ceil((items.length - start) / left);
    const low = Math.max(start + 1, items.length - (left - 1) * capacity);
    const high = Math.min(start + capacity, items.length - left + 1);
    let end = ideal;
    for (let i = low; i <= high; i++) {
      if (items[i - 1]?.ids[0] === items[i]?.ids[0]) continue;
      if (end === ideal || Math.abs(i - ideal) < Math.abs(end - ideal)) end = i;
      if (end === ideal) break;
    }
    sections.push(items.slice(start, end));
    start = end;
  }
  sections.push(items.slice(start));
  return sections;
}

function layout(items: Row[], width: number, height: number) {
  const count = items.length;
  const narrow = width <= 490;
  const column = narrow ? 365 : 470;
  const row = narrow ? 37 : 58;
  const padding = narrow ? 8 : 24;
  let columns = 1;
  let fit = 0;
  for (let n = 1; n <= count; n++) {
    const scale = Math.min(width / (n * column), height / (Math.ceil(count / n) * row + padding));
    if (scale > fit) {
      columns = n;
      fit = scale;
    }
  }
  const minimum = Math.ceil(count / columns);
  const available = fit ? Math.floor((height / fit - padding) / row) : minimum;
  const sections = partition(items, columns, Math.max(minimum, available));
  const rows = Math.max(...sections.map((section) => section.length));
  return {
    sections,
    width: Math.max(column * columns, Math.min(780 * columns, width)),
    height: Math.max(row * rows + padding, Math.min(90 * rows + padding, height)),
  };
}

export function Diagram({
  view,
  controls,
  focus,
  depth,
  refresh,
}: {
  view: View;
  controls: ReactNode;
  focus: string;
  depth?: number;
  refresh: (level: number) => void;
}) {
  const { edges, max_depth: max } = view.projection;
  const level = Math.min(depth ?? view.projection.depth, max);
  const overview = !!view.graph.overview?.length;
  const items = useMemo(
    () => (overview ? edges : [...Map.groupBy(edges, (row) => row.ids[0]).values()].flat()),
    [edges, overview],
  );
  const notes = new Set<string>();
  for (const { target } of view.notes) {
    if ('concept' in target) notes.add(target.concept);
    if ('assertion' in target) notes.add(target.assertion);
  }

  return (
    <Canvas
      label="Relationships from subject through verb to object"
      selected={focus}
      controls={
        <>
          {controls}
          <label title="Relationship depth">
            Depth <strong>{level}</strong>
            <input
              type="range"
              min={0}
              max={max}
              value={level}
              disabled={!max}
              aria-label="Relationship depth"
              onChange={(event) => {
                refresh(event.target.valueAsNumber);
              }}
            />
          </label>
        </>
      }
    >
      {(width, height) => {
        const { sections, ...size } = layout(items, width, height);
        return {
          ...size,
          content: sections.map((rows, index) => (
            <Relationships key={index} {...{ view, focus, notes }} items={rows} />
          )),
        };
      }}
    </Canvas>
  );
}
