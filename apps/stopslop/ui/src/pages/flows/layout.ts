import type { FlowLibrary, Schema } from '@/api/http';

export type FlowView = NonNullable<FlowLibrary['current']>;

export type FlowNode = {
  id: string;
  step: Schema['Flow']['steps'][string];
  exits: Transition[];
  rank: number;
  x: number;
  y: number;
  height: number;
  left: number;
  right: number;
};

export type Transition = {
  to: FlowNode;
  label?: 'Yes' | 'No';
  loop: boolean;
  lane: number;
};

export const nodeWidth = 224;
const column = nodeWidth + 34;
const gap = 40;
const margin = 30;

type Visit = { id: string; from?: FlowNode; label?: Transition['label'] } | { finish: FlowNode };

function card(flow: Schema['Flow'], id: string): FlowNode {
  const step = flow.steps[id];
  if (!step) throw new Error(`Missing flow step “${id}”.`);
  const height = 'next' in step.exit ? 88 : 112;
  return { id, step, height, rank: 0, x: 0, y: 0, left: 0, right: 0, exits: [] };
}

// Only an edge to an active ancestor closes a loop. A second route to a finished node is a join.
export function ordered(flow: Schema['Flow']) {
  const nodes = new Map<string, FlowNode>();
  const visiting = new Set<string>();
  const finished: FlowNode[] = [];
  const pending: Visit[] = [{ id: flow.start }];
  for (let visit = pending.pop(); visit; visit = pending.pop()) {
    if ('finish' in visit) {
      visiting.delete(visit.finish.id);
      finished.push(visit.finish);
      continue;
    }
    const { id, from, label } = visit;
    const known = nodes.get(id);
    const node = known ?? card(flow, id);
    from?.exits.push({ label, loop: visiting.has(id), to: node, lane: 0 });
    if (known) continue;

    nodes.set(id, node);
    visiting.add(id);
    pending.push({ finish: node });
    const { exit } = node.step;
    // The stack visits the last choice pushed first.
    if ('branch' in exit) {
      pending.push({ id: exit.branch.no, from: node, label: 'No' });
      pending.push({ id: exit.branch.yes, from: node, label: 'Yes' });
    }
    if ('next' in exit) pending.push({ id: exit.next, from: node });
  }
  // Place joins below all of their forward predecessors.
  for (const node of finished.reverse()) {
    for (const edge of node.exits) {
      if (!edge.loop) edge.to.rank = Math.max(edge.to.rank, node.rank + 1);
    }
  }
  return [...nodes.values()].sort((a, b) => a.rank - b.rank);
}

// Sources arrive in rank order. Any earlier span starts before this span ends,
// so only its last occupied rank can block this lane.
function lanes(nodes: FlowNode[], loops: boolean) {
  const ends: number[] = [];
  for (const node of nodes) {
    for (const edge of node.exits) {
      if (edge.loop !== loops || edge.to.rank === node.rank + 1) continue;
      const first = Math.min(node.rank, edge.to.rank);
      const free = ends.findIndex((last) => last < first);
      const lane = free < 0 ? ends.length : free;
      ends[lane] = Math.max(node.rank, edge.to.rank);
      edge.lane = 16 * (lane + 1);
    }
  }
  return ends.length * 16;
}

type Rows = FlowNode[][];

type Span = { start: number; end: number };

function groupByRank(rows: Rows) {
  // A branch, its join and any back edge stay in the same column.
  const ends = rows.map((_, rank) => rank + 1);
  for (const node of rows.flat()) {
    for (const { to, label } of node.exits) {
      if (!label && to.rank === node.rank + 1) continue;
      const start = Math.min(node.rank, to.rank);
      ends[start] = Math.max(ends[start] ?? 0, node.rank + 1, to.rank + 1);
    }
  }
  // All rows in an overlapping span share its final end.
  const groups: Span[] = [];
  let group = { start: 0, end: 0 };
  for (const [rank, end] of ends.entries()) {
    if (rank === group.end) group = { start: rank, end };
    group.end = Math.max(group.end, end);
    groups.push(group);
  }
  return groups;
}

type MeasuredRow = {
  rank: number;
  top: number;
  width: number;
  group: Span;
  wider?: MeasuredRow;
};

function rowHeight(row: FlowNode[]) {
  return row.reduce((max, node) => Math.max(max, node.height), 0);
}

// Measure each row once. A column can skip every row up to the next wider one.
function measure(rows: Rows) {
  const groups = groupByRank(rows);
  const ranks: MeasuredRow[] = [];
  let bottom = 0;
  for (const [rank, group] of groups.entries()) {
    const row = rows[rank] ?? [];
    ranks.push({ rank, group, top: bottom, width: row.length * column });
    bottom += rowHeight(row) + gap;
  }
  let next: MeasuredRow | undefined;
  for (const row of ranks.toReversed()) {
    while (next && next.width <= row.width) next = next.wider;
    row.wider = next;
    next = row;
  }
  return { ranks, bottom };
}

function wrap(rows: ReturnType<typeof measure>, limit: number, gutter: number) {
  const panels = [];
  let width = 0;
  let height = 0;
  let start = rows.ranks[0];
  while (start) {
    // Take the last complete group. An oversized group occupies its own column.
    const cut = rows.ranks[start.rank + limit];
    const end = cut ? Math.max(start.group.end, cut.group.start) : rows.ranks.length;
    let widest = start;
    while (widest.wider && widest.wider.rank < end) widest = widest.wider;
    const next = rows.ranks[end];
    height = Math.max(height, (next?.top ?? rows.bottom) - start.top + margin * 2 - gap);
    panels.push({ start: start.rank, end, x: width, width: widest.width });
    width += widest.width + gutter;
    start = next;
  }
  return { panels, width, height };
}

// Try fewer turns first. Retain the first fit on ties and stop at the current width limit.
function columns(rows: Rows, viewport: { width: number; height: number }, gutter: number) {
  const measured = measure(rows);
  let best = wrap(measured, rows.length, gutter);
  let scale = 0;
  for (let limit = rows.length; limit > 0; limit--) {
    const plan = limit === rows.length ? best : wrap(measured, limit, gutter);
    const across = viewport.width / plan.width;
    const fit = Math.min(across, viewport.height / plan.height, 1.15);
    if (fit > scale) {
      best = plan;
      scale = fit;
    }
    if (scale >= across || scale >= 1.15) break;
  }
  return best;
}

export function arrange(flow: Schema['Flow'], viewport: { width: number; height: number }) {
  const nodes = ordered(flow);
  const rows = [...Map.groupBy(nodes, (node) => node.rank).values()];
  const left = lanes(nodes, true);
  const right = lanes(nodes, false);
  const { width, height, panels } = columns(rows, viewport, left + right);
  for (const panel of panels) {
    const center = panel.x + left + panel.width / 2;
    let y = margin;
    for (const row of rows.slice(panel.start, panel.end)) {
      row.forEach((node, i) => {
        node.x = center + (i - (row.length - 1) / 2) * column;
        node.y = y;
        node.left = panel.x + left;
        node.right = node.left + panel.width;
      });
      y += rowHeight(row) + gap;
    }
  }
  return { nodes, width, height };
}

export type Diagram = ReturnType<typeof arrange>;

/** Leave room below the card for the branch label and approach each target from above. */
export function connector(from: FlowNode, edge: Transition) {
  const { to, lane, loop, label } = edge;
  const other = from.exits.find((item) => item !== edge);
  const direction = (item: Transition) => (item.loop ? 0 : item.lane ? from.right : item.to.x);
  const offset = other ? direction(edge) - direction(other) : 0;
  const left = offset === 0 ? label === 'Yes' : offset < 0;
  const x = from.x + (label ? (left ? -52 : 52) : 0);
  const y = from.y + from.height;
  const bottom = to.y - 7;
  if (from.right < to.right) {
    const target = to.x;
    const side = (from.right + to.left) / 2;
    const path = `M${x} ${y} v10 q0 8 8 8 H${side - 8} q8 0 8 -8 V${bottom - 6} q0 -8 8 -8 H${target - 8} q8 0 8 8 V${bottom}`;
    return { x, y, target, bottom, path };
  }
  if (!lane) {
    const target = to.x + Math.sign(from.x - to.x) * 36;
    const bend = y + (bottom - y) * 0.68;
    const path = `M${x} ${y} V${y + 16} C${x} ${bend} ${target} ${bend - 2} ${target} ${bottom}`;
    return { x, y, target, bottom, path };
  }
  const side = loop ? from.left - lane + 8 : from.right + lane - 8;
  const target = to.x + (loop ? -82 : 82);
  const radius = loop ? -8 : 8;
  const turn = y + (label ? 26 : 22);
  const enter = bottom - 14;
  const path = [
    `M${x} ${y} V${turn - 8} q0 8 ${radius} 8 H${side - radius} q${radius} 0 ${radius} ${radius}`,
    `V${enter - radius} q0 ${radius} ${-radius} ${radius} H${target + radius} q${-radius} 0 ${-radius} 8 V${bottom}`,
  ].join(' ');
  return { x, y, target, bottom, path };
}
