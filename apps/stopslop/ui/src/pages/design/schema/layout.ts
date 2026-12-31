import dagre from '@dagrejs/dagre';

import { arrange as place } from '../containers/layout';
import { route } from '../layout';
import { tally, type View } from '../model';
import { components, type Edge, foreignKey, type Table } from './model';

function card({ id, name, storage, columns, implicit, primary, foreign, joins }: Table) {
  const declared = columns.filter((key) => !implicit.has(key));
  const summary = [tally(declared.length, 'column'), storage].filter(Boolean).join(' · ');
  const keys = new Set([...foreign, ...joins]);
  const ordered = columns.filter((key) => keys.has(key));
  const visible = new Set([...primary, ...ordered, ...keys]);
  const rows = (visible.size ? [...visible] : declared.slice(0, 3)).map((key) => {
    const pk = primary.has(key);
    const fk = foreign.has(key);
    const join = !pk && !fk && joins.has(key);
    const title = [
      key,
      pk && 'Primary key',
      fk && foreignKey,
      join && 'Join',
      implicit.has(key) && 'Implicit column',
    ]
      .filter(Boolean)
      .join(' · ');
    return { key, pk, fk, join, title };
  });
  const description = [summary, ...rows.map((row) => row.title)].join(', ');
  const longest = Math.max(
    ...rows.map(({ key, pk, fk }) => key.length * 8.5 + (pk && fk ? 74 : 62)),
  );
  const width = Math.min(290, Math.max(136, name.length * 9 + 24, longest));
  const header = 12 + 20 * Math.ceil((name.length * 9) / (width - 24));
  return {
    id,
    name,
    summary,
    description,
    rows,
    width,
    header,
    height: header + 30 + rows.length * 22,
  };
}

function caption({ from, to, columns, target, cascade }: Edge, count: number) {
  if (from !== to && count === 1) return cascade ? 'CASCADE' : '';
  if (from === to && columns.length > 1) {
    const pairs = columns.flatMap((column, i) => {
      const other = target[i];
      return other && column !== other ? [column + ' → ' + other] : [];
    });
    const mapping = pairs.join(', ');
    if (mapping && mapping.length <= 18) return mapping;
  }
  const label = columns.join(', ');
  return label.length > 18 ? label.slice(0, 17) + '…' : label;
}

// Dagre reserves space for each loop but crosses their ends. Nest them on the free side.
function loop(
  box: dagre.Node,
  center: { x: number; y: number },
  { across, fraction }: { across: boolean; fraction: number },
) {
  const span = (across ? box.width / 2 : box.height * 0.4) * fraction;
  const rim = across ? box.y + box.height / 2 : box.x + box.width / 2;
  const bend = across ? center.y : center.x;
  const point = (offset: number, depth: number) =>
    across ? { x: box.x + offset, y: depth } : { x: depth, y: box.y + offset };
  return route([point(-span, rim), point(-span, bend), point(span, bend), point(span, rim)]);
}

function arrange(tables: Table[], rankdir: 'LR' | 'TB') {
  const graph = new dagre.graphlib.Graph({ multigraph: true, compound: true });
  const grouped = tables.some((table) => table.container);
  graph.setGraph({
    rankdir,
    nodesep: 24,
    ranksep: grouped ? 20 : 38,
    edgesep: 18,
    marginx: 16,
    marginy: grouped ? 30 : 16,
  });
  const cards = tables.map(card);
  for (const { id, width, height } of cards) graph.setNode(id, { width, height });
  const links = tables.flatMap(({ outgoing }) => {
    const loops = outgoing.filter(({ from, to }) => from === to);
    return outgoing.map((edge) => {
      const { from, to, id } = edge;
      const text = caption(edge, outgoing.length);
      const width = text ? text.length * 7.5 + 10 : 0;
      graph.setEdge(from, to, { width, height: 20, labelpos: 'c' }, id);
      const fraction = (loops.indexOf(edge) + 1) / (loops.length + 1);
      return { ...edge, text, width, fraction };
    });
  });
  const frames = place(graph, tables);
  return {
    frames,
    width: Math.ceil(graph.graph().width ?? 0),
    height: Math.ceil(graph.graph().height ?? 0),
    cards: cards.map((card) => ({ ...card, box: graph.node(card.id) })),
    links: links.map((edge) => {
      const { points } = graph.edge(edge.from, edge.to, edge.id);
      const middle = Math.floor(points.length / 2);
      const center = points[middle];
      // Pin the curve to the label instead of rounding off a sharp turn there.
      if (edge.text && center) points.splice(middle, 0, center);
      const path =
        center && edge.fraction
          ? loop(graph.node(edge.from), center, {
              across: rankdir === 'LR',
              fraction: edge.fraction,
            })
          : route(points);
      return { ...edge, path, center };
    }),
  };
}

export type Group = ReturnType<typeof arrange>;

// Wrap whole components, keeping isolated tables out of the connected ranks.
function pack(groups: Group[], limit: number, vertical: boolean) {
  let length = 0;
  let depth = 0;
  let line = 0;
  let widest = 0;
  for (const group of groups) {
    const along = vertical ? group.height : group.width;
    if (line + along > limit) {
      depth += widest;
      line = widest = 0;
    }
    line += along;
    length = Math.max(length, line);
    widest = Math.max(widest, vertical ? group.width : group.height);
  }
  depth += widest;
  return { groups, vertical, width: vertical ? depth : length, height: vertical ? length : depth };
}

export function schemaLayout(view: View) {
  const parts = components(view);
  const layouts = (['LR', 'TB'] as const).map((dir) => {
    const dimension = dir === 'TB' ? 'height' : 'width';
    const groups = parts
      .map((part) => arrange(part, dir))
      .sort((a, b) => b[dimension] - a[dimension]);
    return { groups, dimension, vertical: dir === 'TB' } as const;
  });

  return (width: number, height: number) => fit(layouts, width && height ? width / height : 1);
}

function fit(
  layouts: { groups: Group[]; dimension: 'width' | 'height'; vertical: boolean }[],
  aspect: number,
) {
  const size = (layout: ReturnType<typeof pack>) => Math.max(layout.width, layout.height * aspect);
  let best = pack([], 0, false);
  for (const { groups, dimension, vertical } of layouts) {
    const scale = vertical ? aspect : 1;
    let limit = 0;
    for (const group of groups) {
      limit += group[dimension];
      if (best.width && limit * scale >= size(best)) break;
      const layout = pack(groups, limit, vertical);
      if (!best.width || size(layout) < size(best)) best = layout;
    }
  }
  return best;
}
