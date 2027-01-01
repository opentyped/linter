import dagre from '@dagrejs/dagre';

import { isUnconditionalClaim, type Relationship } from '@/_components/design/relationships';

import type { View } from '../model';

export function membership(view: View) {
  const groups = Object.entries(view.graph.containers ?? {});
  return new Map(
    groups.flatMap(([group, members]) => members.map((name) => [name, group] as const)),
  );
}

// Only graph containers are editable. A declared parent can fill a gap, never move a member.
export function groupsFor(view: View, links: Relationship[]) {
  const groups = membership(view);
  const display = view.ontologies[view.graph.ontology]?.display;
  const parent = display?.group_by;
  if (!display || !parent) return groups;
  const names = new Map(Object.entries(view.entity_ids).map(([name, id]) => [id, name]));
  const parents = links
    .filter(
      ({ signature }) =>
        signature?.from === parent.type &&
        signature.verb === parent.verb &&
        signature.to === display.card,
    )
    .filter(isUnconditionalClaim);
  for (const [id, relations] of Map.groupBy(parents, (link) => link.to)) {
    const member = names.get(id);
    const owners = new Set(relations.map((link) => names.get(link.from)));
    const [owner] = owners;
    if (member && owner && owners.size === 1 && !groups.has(member)) groups.set(member, owner);
  }
  return groups;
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
