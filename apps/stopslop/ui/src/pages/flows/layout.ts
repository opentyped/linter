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

// Discover the entry first and keep yes before no. Only an edge to an active
// ancestor closes a loop. A second route to a finished node is a join.
export function ordered(flow: Schema['Flow']) {
  const nodes = new Map<string, FlowNode>();
  const visiting = new Set<string>();
  const finished: FlowNode[] = [];

  function walk(id: string): FlowNode {
    const known = nodes.get(id);
    if (known) return known;
    const step = flow.steps[id];
    if (!step) throw new Error(`Missing flow step “${id}”.`);
    const { exit } = step;
    const height = 'next' in exit ? 88 : 112;
    const node: FlowNode = { id, step, height, rank: 0, x: 0, y: 0, left: 0, right: 0, exits: [] };
    nodes.set(id, node);
    visiting.add(id);
    const connect = (to: string, label?: Transition['label']) => {
      const loop = visiting.has(to);
      node.exits.push({ label, loop, to: walk(to), lane: 0 });
    };
    if ('next' in exit) connect(exit.next);
    if ('branch' in exit) {
      connect(exit.branch.yes, 'Yes');
      connect(exit.branch.no, 'No');
    }
    visiting.delete(id);
    finished.push(node);
    return node;
  }

  walk(flow.start);
  // Place joins below all of their forward predecessors.
  for (const node of finished.reverse()) {
    for (const edge of node.exits) {
      if (!edge.loop) edge.to.rank = Math.max(edge.to.rank, node.rank + 1);
    }
  }
  return [...nodes.values()].sort((a, b) => a.rank - b.rank);
}

// Long edges share a side lane only if their vertical spans are disjoint.
function lanes(nodes: FlowNode[], loops: boolean) {
  const used: Set<number>[] = [];
  for (const node of nodes) {
    for (const edge of node.exits) {
      if (edge.loop !== loops || edge.to.rank === node.rank + 1) continue;
      const first = Math.min(node.rank, edge.to.rank);
      const length = Math.abs(node.rank - edge.to.rank) + 1;
      const rows = new Set(Array.from({ length }, (_, i) => first + i));
      const lane = used.find((taken) => taken.isDisjointFrom(rows)) ?? new Set<number>();
      if (!used.includes(lane)) used.push(lane);
      for (const rank of rows) lane.add(rank);
      edge.lane = 16 * (used.indexOf(lane) + 1);
    }
  }
  return used.length * 16;
}

type Rows = FlowNode[][];

// A branch, its join and any back edge stay in the same column.
function blocks(rows: Rows) {
  const together = new Set<number>();
  for (const { rank, exits } of rows.flat()) {
    for (const { to, label } of exits) {
      if (!label && to.rank === rank + 1) continue;
      for (let i = Math.min(rank, to.rank); i < Math.max(rank, to.rank); i++) together.add(i);
    }
  }
  const groups: Rows[] = [];
  let group: Rows = [];
  for (const [i, row] of rows.entries()) {
    group.push(row);
    if (!together.has(i)) {
      groups.push(group);
      group = [];
    }
  }
  return groups;
}

function dimensions(rows: Rows) {
  const width = Math.max(...rows.map((row) => row.length)) * column;
  const height = rows.reduce((y, row) => y + rowHeight(row) + gap, margin * 2 - gap);
  return { rows, width, height };
}

function rowHeight(row: FlowNode[]) {
  return Math.max(...row.map((node) => node.height));
}

// Compare the scale of the whole diagram. Prefer fewer turns when both fit.
function columns(rows: Rows, viewport: { width: number; height: number }, gutter: number) {
  const { width, height } = viewport;
  const groups = blocks(rows);
  let best = [dimensions(rows)];
  let scale = 0;
  for (let limit = rows.length; limit > 0; limit--) {
    const parts: Rows[] = [];
    let part: Rows = [];
    for (const group of groups) {
      if (part.length && part.length + group.length > limit) {
        parts.push(part);
        part = [];
      }
      part.push(...group);
    }
    parts.push(part);
    const panels = parts.map(dimensions);
    const w = panels.reduce((total, panel) => total + panel.width + gutter, 0);
    const h = Math.max(...panels.map((panel) => panel.height));
    const fit = Math.min(width / w, height / h, 1.15);
    if (fit > scale) {
      best = panels;
      scale = fit;
    }
    if (scale >= width / w || scale >= 1.15) break;
  }
  return best;
}

export function arrange(flow: Schema['Flow'], viewport: { width: number; height: number }) {
  const nodes = ordered(flow);
  const rows = [...Map.groupBy(nodes, (node) => node.rank).values()];
  const left = lanes(nodes, true);
  const right = lanes(nodes, false);
  const panels = columns(rows, viewport, left + right);
  let width = 0;
  for (const panel of panels) {
    const center = width + left + panel.width / 2;
    let y = margin;
    for (const row of panel.rows) {
      row.forEach((node, i) => {
        node.x = center + (i - (row.length - 1) / 2) * column;
        node.y = y;
        node.left = width + left;
        node.right = node.left + panel.width;
      });
      y += rowHeight(row) + gap;
    }
    width += left + panel.width + right;
  }
  return { nodes, width, height: Math.max(...panels.map((panel) => panel.height)) };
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
