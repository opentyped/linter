import dagre from '@dagrejs/dagre';

import { normalized } from '@/_components/design/ontology';

import { route } from '../layout';
import { tally } from '../model';
import type { Item, Model } from './model';

function group(name: string, members: Item[], compact: boolean) {
  const types = Map.groupBy(members, (item) => item.type);
  const domain = types.get('Domain')?.[0];
  const contents = types.get('Package') ?? types.get('Resource') ?? types.get('Program') ?? members;
  const rows = compact ? [] : contents.slice(0, contents.length > 7 ? 3 : 7);
  const more = contents.length - rows.length;
  const summary = ['Package', 'Operation', 'Resource', 'Event', 'Program', 'Surface']
    .flatMap((type) => {
      const n = types.get(type)?.length;
      return n ? [tally(n, type.toLowerCase())] : [];
    })
    .slice(0, compact ? 1 : 2)
    .join(' · ');
  return { name, rows, more, domain, summary };
}

function connections({ links, byId, stale }: Model) {
  return links.flatMap(({ id, from, to, attributes, claim, text }) => {
    const source = byId.get(from);
    const target = byId.get(to);
    if (!source || !target || stale.has(id)) return [];
    const verb = normalized(claim.triple.predicate);
    const dependency = verb === 'depend on' && attributes.scope === 'runtime';
    if (!dependency && !['read', 'write', 'create', 'release'].includes(verb)) return [];
    return [{ id, source, target, dependency, text, note: attributes.reason ?? attributes.when }];
  });
}

type Relation = ReturnType<typeof connections>[number];

function endpoints(relations: Relation[]) {
  const entries = Map.groupBy(relations, ({ source, target, dependency }) =>
    JSON.stringify([source.area, target.area, dependency]),
  );
  return [...entries].flatMap(([key, relations]) => {
    const first = relations[0];
    if (!first || first.source.area === first.target.area) return [];
    const from = first.source.area;
    const to = first.target.area;
    return [{ key, from, to, relations, dependency: first.dependency }];
  });
}

type Pair = ReturnType<typeof endpoints>[number];

function structure(names: string[], pairs: Pair[], compact: boolean) {
  const graph = new dagre.graphlib.Graph();
  const { margin, vertical, gap, separation, size } = compact
    ? { margin: 20, vertical: 12, gap: 38, separation: 24, size: { width: 181, height: 53 } }
    : { margin: 80, vertical: 18, gap: 138, separation: 36, size: { width: 464, height: 76 } };
  graph.setGraph({
    rankdir: 'TB',
    align: 'UL',
    ranksep: separation,
    nodesep: gap,
    marginx: margin,
    marginy: vertical,
  });
  for (const name of names) graph.setNode(name, { ...size });
  for (const { from, to } of pairs) graph.setEdge(from, to, {});
  // Let Dagre route complex layouts. In a narrow hierarchy, reserve the gutters for shortcuts.
  if (dagre.graphlib.alg.isAcyclic(graph)) {
    for (const { from, to } of pairs) {
      graph.removeEdge(from, to);
      if (!dagre.graphlib.alg.preorder(graph, from).includes(to)) graph.setEdge(from, to, {});
    }
  }
  dagre.layout(graph);
  const outer = 2 * margin + 2 * size.width;
  if ((graph.graph().width ?? 0) > outer + gap * 1.5) {
    for (const { from, to } of pairs) graph.setEdge(from, to, {});
    dagre.layout(graph);
  }
  return graph;
}

// Keep long edges in the gutter facing both endpoints. Spread their arrowheads along the frame.
function shortcuts(graph: dagre.graphlib.Graph, pairs: Pair[], compact: boolean) {
  const width = graph.graph().width ?? 0;
  const bySide = Map.groupBy(pairs, ({ from, to }) => {
    const a = graph.node(from),
      b = graph.node(to);
    return Math.abs(a.x - b.x) > a.width ? 0 : a.x > width / 2 ? 1 : -1;
  });
  const paths = new Map<string, string>();
  for (const [side, edges] of bySide) {
    const gap = side === 0 ? width / 2 : side < 0 ? 0 : width;
    const spacing = (compact ? 18 : 66) / (edges.length + 1);
    const order = edges.toSorted((a, b) => graph.node(a.from).y - graph.node(b.from).y);
    order.forEach(({ from, to, key }, i) => {
      const a = graph.node(from),
        b = graph.node(to);
      const out = side || Math.sign(b.x - a.x);
      const into = side || -out;
      const lane =
        side === 0
          ? gap + (i - (order.length - 1) / 2) * spacing * 1.6
          : gap - side * spacing * (i + 1);
      const offset = (i + 1) / (order.length + 1) - 0.5;
      const x = a.x + (out * a.width) / 2;
      const y = a.y + offset * (a.height - 14);
      const tx = b.x + (into * b.width) / 2;
      const ty = b.y + offset * (b.height - 14);
      const r = compact ? 2 : 6;
      paths.set(
        key,
        `M${x} ${y} H${lane - out * r} Q${lane} ${y} ${lane} ${y + r} V${ty - r} Q${lane} ${ty} ${lane - into * r} ${ty} H${tx}`,
      );
    });
  }
  return paths;
}

export function layout(model: Model, compact: boolean) {
  const relations = connections(model);
  const pairs = endpoints(relations);
  const graph = structure([...model.areas.keys()], pairs, compact);
  const frames = [...model.areas].map(([name, items]) => ({
    ...group(name, items, compact),
    box: graph.node(name),
  }));
  const extra = shortcuts(
    graph,
    pairs.filter((e) => !graph.hasEdge(e.from, e.to)),
    compact,
  );
  const edges = pairs.map((edge) => {
    const line = graph.edge(edge.from, edge.to);
    return { ...edge, path: extra.get(edge.key) ?? route(line.points), shortcut: !line };
  });
  return {
    frames,
    edges,
    relations,
    width: graph.graph().width ?? 0,
    height: graph.graph().height ?? 0,
    compact,
  };
}

export type Layout = ReturnType<typeof layout>;

export type Frame = Layout['frames'][number];

export type Edge = Layout['edges'][number];
