import type { Frame } from './layout';

type Node = { id: string; name: string; container?: string; order?: number };
type Connection = { from: string; to: string };
type Group = { name?: string; items: Node[] };
type Position = { x: number; y: number; channel: number; row: number };
const column = 244;
const gutter = 88;
const width = 186;

function groups({ entities, links }: { entities: Node[]; links: Connection[] }) {
  const members = Map.groupBy(entities, (node) => node.container);
  const degree = new Map<string, number>();
  for (const { from, to } of links) {
    degree.set(from, (degree.get(from) ?? 0) + 1);
    degree.set(to, (degree.get(to) ?? 0) + 1);
  }
  return Array.from(members, ([name, items]) => ({
    name,
    items: items.sort(
      (a, b) =>
        (a.order ?? 0) - (b.order ?? 0) ||
        (degree.get(b.id) ?? 0) - (degree.get(a.id) ?? 0) ||
        a.name.localeCompare(b.name),
    ),
  })).sort((a, b) => b.items.length - a.items.length);
}

// Use the same column boundaries across bands so even long wires have a clear lane.
function pack(groups: Group[], rows: number, columns: number, row: number) {
  const bands: { used: number; groups: Group[] }[] = [];
  let cursor = 0;
  let previous = 0;
  for (const group of groups) {
    const size = Math.ceil(group.items.length / rows);
    // Earlier bands still lack space for another group of this size.
    if (size !== previous) cursor = 0;
    previous = size;
    let band = bands[cursor];
    while (band && band.used + size > columns) band = bands[++cursor];
    if (!band) {
      band = { used: 0, groups: [] };
      bands.push(band);
    }
    band.groups.push(group);
    band.used += size;
  }
  return {
    bands,
    rows,
    row,
    width: Math.max(...bands.map((b) => b.used)) * column,
    height: bands.length * (rows * row + gutter) + 12,
  };
}

function fit(groups: Group[], count: number, aspect: number, row: number) {
  const longest = Math.max(...groups.map((g) => g.items.length));
  const across = Math.ceil(Math.sqrt((count * row * aspect) / column));
  let best = pack(groups, Math.ceil(longest / across), across, row);
  const extent = (plan: typeof best) => Math.max(plan.width / aspect, plan.height);
  for (let rows = 1; rows <= longest && rows * row < extent(best); rows++) {
    for (let columns = 1; columns <= across * 2; columns++) {
      const plan = pack(groups, rows, columns, row);
      if (extent(plan) < extent(best)) best = plan;
    }
  }
  return best;
}

function position(plan: ReturnType<typeof pack>) {
  const frames: Frame[] = [];
  const { row } = plan;
  const boxes = new Map<string, Position>();
  const bandHeight = plan.rows * row;
  for (const [band, { groups }] of plan.bands.entries()) {
    const top = band * (bandHeight + gutter) + gutter;
    let left = 0;
    for (const { name, items } of groups) {
      const count = items.length;
      const cols = Math.ceil(count / plan.rows);
      const span = cols * column;
      const box = {
        x: left + span / 2,
        y: top + bandHeight / 2,
        width: span - 16,
        height: bandHeight + 8,
      };
      if (name) frames.push({ name, count, box });
      const lines = Math.ceil(count / cols);
      for (const [i, item] of items.entries()) {
        const x = left + (Math.floor(i / lines) + 0.5) * column;
        const y = top + ((i % lines) + 0.5) * row;
        boxes.set(item.id, { x, y, row, channel: top + bandHeight + 18 });
      }
      left += span;
    }
  }
  return { frames, boxes };
}

function wire(a: Position, b: Position, offset: number) {
  const { row } = a;
  const side = Math.sign(b.x - a.x) || (a.y > b.y ? -1 : 1);
  const end = a.x === b.x ? side : -side;
  const lane = offset * 8;
  const start = a.x + (side * width) / 2;
  const finish = b.x + (end * width) / 2;
  const x = a.x + (side * column) / 2 + lane;
  const tx = b.x + (end * column) / 2 + lane;
  const from = a.y + offset * 13;
  const to = b.y + offset * 13;
  if (a === b) return `M${start} ${from - 5} c38 -12 38 22 0 10`;
  if (x === tx) return `M${start} ${from} H${x} V${to} H${finish}`;
  const y =
    a.channel === b.channel
      ? a.y + ((b.y < a.y ? -1 : 1) * row) / 2 + lane * 0.7
      : Math.min(a.channel, b.channel) + lane;
  return `M${start} ${from} H${x} V${y} H${tx} V${to} H${finish}`;
}

type Records<N = Node, L = Connection> = { entities: N[]; links: L[] };

export function dense(records: Records) {
  return records.entities.length > 40 || records.links.length > 60;
}

export function gridLayout<N extends Node, L extends Connection>(
  records: Records<N, L>,
  height = 38,
) {
  const source = {
    entities: records.entities,
    groups: groups(records),
    pairs: Array.from(
      Map.groupBy(records.links, (edge) => JSON.stringify([edge.from, edge.to])).values(),
    ),
  };
  const render = (aspect: number) => grid(source, aspect, height);
  type Plan = ReturnType<typeof render>;
  // Keep the displayed plan through repaints. Other sizes may be reclaimed after a resize.
  const sizes = new Map<number, WeakRef<Plan>>();
  let active: { aspect: number; plan: Plan } | undefined;
  return (width: number, viewHeight: number) => {
    const aspect =
      width && viewHeight
        ? Math.max(0.5, Math.min(3, Math.round((4 * width) / viewHeight) / 4))
        : 1.75;
    if (active?.aspect === aspect) return active.plan;
    const cached = sizes.get(aspect)?.deref();
    const plan = cached ?? render(aspect);
    if (!cached) sizes.set(aspect, new WeakRef(plan));
    active = { aspect, plan };
    return plan;
  };
}

function grid<N extends Node, L extends Connection>(
  { entities, groups, pairs }: { entities: N[]; groups: Group[]; pairs: L[][] },
  aspect: number,
  height: number,
) {
  const plan = fit(groups, entities.length, aspect, height + 18);
  const { frames, boxes } = position(plan);
  const nodes = entities.flatMap((item) => {
    const point = boxes.get(item.id);
    return point ? [{ ...item, box: { x: point.x, y: point.y, width, height } }] : [];
  });
  const edges = pairs.flatMap((links, index) => {
    const [first] = links;
    if (!first) return [];
    const a = boxes.get(first.from);
    const b = boxes.get(first.to);
    if (!a || !b) return [];
    return links.map((link, i) => {
      const offset = links.length === 1 ? ((index % 9) - 4) / 4 : (2 * i + 1) / links.length - 1;
      return { ...link, path: wire(a, b, offset) };
    });
  });
  return {
    nodes,
    frames,
    edges,
    compact: true,
    dense: true,
    width: plan.width,
    height: plan.height,
  };
}
