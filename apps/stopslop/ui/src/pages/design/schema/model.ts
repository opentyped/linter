import dagre from '@dagrejs/dagre';

import { normalized } from '@/_components/design/ontology';
import { relationships } from '@/_components/design/relationships';

import { membership } from '../containers/layout';
import type { Claim, View } from '../model';

export const foreignKey = 'Foreign key';

export const applicationJoin = 'Application join';

function links(view: View) {
  return relationships(view).filter(
    ({ claim }) => !claim.triple.negative && !claim.proposal && !claim.rule,
  );
}

export type Edge = {
  id: string;
  from: string;
  to: string;
  columns: string[];
  target: string[];
  match: boolean;
  cascade: boolean;
  title: string;
};

export function names(value: unknown): string[] {
  return Array.isArray(value)
    ? value.filter((name): name is string => typeof name === 'string')
    : [];
}

function table(
  id: string,
  name: string,
  container: string | undefined,
  properties: Record<string, unknown> = {},
) {
  const { primary_key, storage } = properties;
  return {
    id,
    name,
    container,
    columns: names(properties.columns),
    storage: typeof storage === 'string' ? storage.split('·')[0]?.trim() : undefined,
    implicit: new Set<string>(),
    primary: new Set(names(primary_key)),
    foreign: new Set<string>(),
    joins: new Set<string>(),
    outgoing: [] as Edge[],
  };
}

export type Table = ReturnType<typeof table>;

function connect(
  id: string,
  child: Table,
  parent: Table,
  match: boolean,
  roles: Claim['triple']['roles'] = {},
) {
  const columns = names(roles.columns);
  const target = names(roles.target);
  const { on_delete, on_update } = roles;
  for (const key of columns) (match ? child.joins : child.foreign).add(key);
  for (const key of target) parent.joins.add(key);
  const title = [
    match ? applicationJoin : foreignKey,
    `${child.name} (${columns.join(', ')}) → ${parent.name} (${target.join(', ')})`,
    typeof on_delete === 'string' && 'ON DELETE ' + on_delete,
    typeof on_update === 'string' && 'ON UPDATE ' + on_update,
  ]
    .filter(Boolean)
    .join(' · ');
  child.outgoing.push({
    id,
    from: child.id,
    to: parent.id,
    columns,
    target,
    match,
    title,
    cascade: !match && on_delete === 'CASCADE',
  });
}

function tables(view: View) {
  const graph = new dagre.graphlib.Graph<Table>();
  const groups = membership(view);
  const firstTable = new Map<string, string>();
  const implicit = new Set<string>();
  for (const [name, entity] of Object.entries(view.graph.entities)) {
    const id = view.entity_ids[name];
    if (!id) continue;
    if (entity.type === 'Column' && entity.properties?.implicit === true) implicit.add(id);
    if (entity.type !== 'Table') continue;
    const container = groups.get(name);
    graph.setNode(id, table(id, name, container, entity.properties));
    // Keep every container in one layout, even when its tables have no joins.
    // Only the table's own outgoing links are drawn.
    if (container) {
      const first = firstTable.get(container);
      if (first) graph.setEdge(first, id, {});
      else firstTable.set(container, id);
    }
  }
  return { graph, implicit };
}

export function components(view: View) {
  const { graph, implicit } = tables(view);
  for (const { id, from, to, claim } of links(view)) {
    if (!graph.hasNode(from)) continue;
    const verb = normalized(claim.triple.predicate);
    const { roles } = claim.triple;
    const column = roles?.column;
    if (verb === 'have' && implicit.has(to) && typeof column === 'string')
      graph.node(from).implicit.add(column);
    if (!graph.hasNode(to) || (verb !== 'reference' && verb !== 'match')) continue;
    connect(id, graph.node(from), graph.node(to), verb === 'match', roles);
    graph.setEdge(from, to, {});
  }
  // Dagre uses insertion order to break ties. Keep the layout independent of assertion IDs.
  for (const id of graph.nodes()) {
    graph
      .node(id)
      .outgoing.sort((a, b) => Number(a.match) - Number(b.match) || a.title.localeCompare(b.title));
  }
  return dagre.graphlib.alg
    .components(graph)
    .map((ids) => ids.map((id) => graph.node(id)).sort((a, b) => a.name.localeCompare(b.name)));
}

export function parts(view: View, table: string) {
  const entities = new Map(Object.entries(view.entity_ids).map(([name, id]) => [id, name]));
  return links(view).flatMap(({ id, from, to, claim, pairs, text }) => {
    if (from !== table && to !== table) return [];
    const key = from === table ? to : from;
    const name = entities.get(key);
    if (!name) return [];
    const item = view.graph.entities[name];
    if (!item) return [];
    const { roles = {}, predicate } = claim.triple;
    return [
      {
        id,
        name,
        key,
        text,
        pairs,
        kind: normalized(predicate),
        incoming: from !== table,
        type: item.type,
        properties: item.properties ?? {},
        roles,
      },
    ];
  });
}

export type Part = ReturnType<typeof parts>[number];
