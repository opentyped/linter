import dagre from '@dagrejs/dagre';

import { dense, gridLayout } from '../containers/grid';
import { arrange as place } from '../containers/layout';
import { route } from '../layout';
import { tally, type View } from '../model';
import { type Card, cardsFor, type Display, type Edge } from './model';

function card(item: Card, display: Display) {
  const { id, name, properties } = item;
  const fields = [...item.rows.values()];
  const declared = fields.filter((row) => !row.implicit);
  const footer = display.footer && properties[display.footer];
  const summary = [
    display.rows && tally(declared.length, display.rows.type.toLowerCase()),
    typeof footer === 'string' && footer.split('·')[0]?.trim(),
  ]
    .filter(Boolean)
    .join(' · ');
  const keys = fields.filter((row) => row.primary);
  const connected = fields.filter((row) => !row.primary && row.markers.size);
  const visible = keys.length || connected.length ? [...keys, ...connected] : declared.slice(0, 3);
  const rows = visible.map(({ key, primary, markers, implicit }) => {
    const labels = [...markers].map(([label, dashed]) => ({ label, dashed }));
    if (primary) labels.unshift({ label: 'PK', dashed: false });
    const title = [key, primary && 'Primary key', ...markers.keys(), implicit && 'Implicit']
      .filter(Boolean)
      .join(' · ');
    return { key, primary, labels, title };
  });
  const description = [summary, ...rows.map((row) => row.title)].filter(Boolean).join(', ');
  const longest = Math.max(
    ...rows.map(({ key, labels }) => key.length * 8.5 + (labels.length > 1 ? 74 : 62)),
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
    height: header + (summary ? 30 : 4) + rows.length * 22,
  };
}

function caption({ from, to, source, target, caption }: Edge, count: number) {
  if (from !== to && count === 1) return caption;
  if (from === to && source.length > 1) {
    const pairs = source.flatMap((column, i) => {
      const other = target[i];
      return other && column !== other ? [column + ' → ' + other] : [];
    });
    const mapping = pairs.join(', ');
    if (mapping && mapping.length <= 18) return mapping;
  }
  const label = source.join(', ') || caption;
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

function arrange(items: Card[], display: Display, rankdir: 'LR' | 'TB') {
  const graph = new dagre.graphlib.Graph({ multigraph: true, compound: true });
  const grouped = items.some((item) => item.container);
  graph.setGraph({
    rankdir,
    nodesep: 24,
    ranksep: grouped ? 20 : 38,
    edgesep: 18,
    marginx: 16,
    marginy: grouped ? 30 : 16,
  });
  const cards = items.map((item) => card(item, display));
  for (const { id, width, height } of cards) graph.setNode(id, { width, height });
  const links = items.flatMap(({ outgoing }) => {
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
  const frames = place(graph, items);
  return {
    frames,
    dense: false,
    width: Math.ceil(graph.graph().width ?? 0),
    height: Math.ceil(graph.graph().height ?? 0),
    cards: cards.map((card) => ({ ...card, box: graph.node(card.id) })),
    links: links.map(({ fraction, ...edge }) => {
      const { points } = graph.edge(edge.from, edge.to, edge.id);
      const middle = Math.floor(points.length / 2);
      const center = points[middle];
      // Pin the curve to the label instead of rounding off a sharp turn there.
      if (edge.text && center) points.splice(middle, 0, center);
      const path =
        center && fraction
          ? loop(graph.node(edge.from), center, {
              across: rankdir === 'LR',
              fraction,
            })
          : route(points);
      return { ...edge, path, center };
    }),
  };
}

export type Group = ReturnType<typeof arrange>;

// Wrap whole components, keeping isolated cards out of the connected ranks.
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

// Containers stay together even without a direct link between their cards.
function components(cards: Map<string, Card>) {
  const graph = new dagre.graphlib.Graph<Card>();
  const first = new Map<string, string>();
  for (const item of cards.values()) graph.setNode(item.id, item);
  for (const { id, container, outgoing } of cards.values()) {
    if (container) {
      const sibling = first.get(container);
      if (sibling) graph.setEdge(sibling, id, {});
      else first.set(container, id);
    }
    for (const { to } of outgoing) graph.setEdge(id, to, {});
  }
  return dagre.graphlib.alg
    .components(graph)
    .map((ids) => ids.map((id) => graph.node(id)).sort((a, b) => a.name.localeCompare(b.name)));
}

export function schemaLayout(view: View, display: Display) {
  const cards = cardsFor(view, display);
  const items = [...cards.values()];
  const links = items.flatMap((item) => item.outgoing);
  if (dense({ entities: items, links })) {
    const entities = items.map((item) => {
      const { rows, ...base } = card(item, display);
      return { ...base, container: item.container, rows: rows.slice(0, 1), header: 32 };
    });
    const layout = gridLayout(
      {
        entities,
        links: links.map((edge) => ({ ...edge, text: '', width: 0, center: undefined })),
      },
      display.rows ? 84 : 60,
    );
    return (width: number, height: number) => {
      const plan = layout(width, height);
      const group = {
        dense: true,
        width: plan.width,
        height: plan.height,
        frames: plan.frames,
        cards: plan.nodes,
        links: plan.edges,
      };
      return { groups: [group], width: plan.width, height: plan.height, vertical: false };
    };
  }
  const parts = components(cards);
  const layouts = (['LR', 'TB'] as const).map((dir) => {
    const dimension = dir === 'TB' ? 'height' : 'width';
    const groups = parts
      .map((part) => arrange(part, display, dir))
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
