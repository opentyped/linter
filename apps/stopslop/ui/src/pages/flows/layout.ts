import type { Schema } from '@/api/http';

export type FlowNode = {
  id: string;
  step: Schema['Step'];
  exits: Transition[];
  rank: number;
  x: number;
  y: number;
  height: number;
};

export type Transition = {
  to: FlowNode;
  label?: 'Yes' | 'No';
  loop: boolean;
  lane: number;
};

export const nodeWidth = 224;
const column = nodeWidth + 34;
const gap = 54;
const margin = 30;

// Discover the entry first and keep yes before no. Only an edge to an active
// ancestor closes a loop. A second route to a finished node is a join.
function ordered(flow: Schema['Flow']) {
  const nodes = new Map<string, FlowNode>();
  const visiting = new Set<string>();
  const finished: FlowNode[] = [];

  function walk(id: string): FlowNode {
    const known = nodes.get(id);
    if (known) return known;
    const step = flow.steps[id];
    if (!step) throw new Error(`Missing flow step “${id}”.`);
    const { exit } = step;
    const height = 'next' in exit ? 72 : 98;
    const node: FlowNode = { id, step, height, rank: 0, x: 0, y: 0, exits: [] };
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

export function arrange(flow: Schema['Flow']) {
  const nodes = ordered(flow);
  const rows = [...Map.groupBy(nodes, (node) => node.rank).values()];
  const left = lanes(nodes, true);
  const right = lanes(nodes, false);
  const width = Math.max(...rows.map((row) => row.length)) * column + left + right;
  const center = (width + left - right) / 2;
  let y = margin;
  for (const row of rows) {
    row.forEach((node, i) => {
      node.x = center + (i - (row.length - 1) / 2) * column;
      node.y = y;
    });
    y += Math.max(...row.map((node) => node.height)) + gap;
  }
  return { nodes, width, height: y - gap + margin, left, right };
}

export type Diagram = ReturnType<typeof arrange>;

/** Leave room below the card for the branch label and approach each target from above. */
export function connector(chart: Diagram, from: FlowNode, edge: Transition) {
  const { to, lane, loop, label } = edge;
  const other = from.exits.find((item) => item !== edge);
  const direction = (item: Transition) => (item.loop ? 0 : item.lane ? chart.width : item.to.x);
  const offset = other ? direction(edge) - direction(other) : 0;
  const left = offset === 0 ? label === 'Yes' : offset < 0;
  const x = from.x + (label ? (left ? -52 : 52) : 0);
  const y = from.y + from.height;
  const bottom = to.y - 7;
  if (!lane) {
    const target = to.x + Math.sign(from.x - to.x) * 36;
    const bend = y + (bottom - y) * 0.68;
    const path = `M${x} ${y} V${y + 16} C${x} ${bend} ${target} ${bend - 2} ${target} ${bottom}`;
    return { x, y, target, bottom, path };
  }
  const side = loop ? chart.left - lane + 8 : chart.width - chart.right + lane - 8;
  const target = to.x + (loop ? -82 : 82);
  const radius = loop ? -8 : 8;
  const turn = y + (label ? 26 : 36);
  const enter = bottom - 14;
  const path = [
    `M${x} ${y} V${turn - 8} q0 8 ${radius} 8 H${side - radius} q${radius} 0 ${radius} ${radius}`,
    `V${enter - radius} q0 ${radius} ${-radius} ${radius} H${target + radius} q${-radius} 0 ${-radius} 8 V${bottom}`,
  ].join(' ');
  return { x, y, target, bottom, path };
}
