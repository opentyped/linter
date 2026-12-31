import dagre from '@dagrejs/dagre';

import type { View } from '../model';

export function membership(view: View) {
  const groups = Object.entries(view.graph.containers ?? {});
  return new Map(
    groups.flatMap(([group, members]) => members.map((name) => [name, group] as const)),
  );
}

type Member = { id: string; container?: string };

// Only the visible members participate. A table and its columns share a frame in the
// entity map, while the schema draws the table alone.
export function arrange(graph: dagre.graphlib.Graph, nodes: Member[]) {
  const groups = new Map<string, number>();
  for (const { id, container } of nodes) {
    if (!container) continue;
    const key = 'container:' + container;
    if (!groups.has(container)) graph.setNode(key, {});
    graph.setParent(id, key);
    groups.set(container, (groups.get(container) ?? 0) + 1);
  }
  dagre.layout(graph);
  return Array.from(groups, ([name, count]) => ({
    name,
    count,
    box: graph.node('container:' + name),
  }));
}

export type Frame = ReturnType<typeof arrange>[number];
