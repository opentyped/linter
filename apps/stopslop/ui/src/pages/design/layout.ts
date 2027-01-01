import dagre from '@dagrejs/dagre';

import { relationships } from '@/_components/design/relationships';
import type { KnowledgeEntity } from '@/api/http';
import { fontFamily } from '@/theme';

import { arrange as place, groupsFor } from './containers/layout';
import type { View } from './model';

type Point = { x: number; y: number };

const pen =
  typeof OffscreenCanvas === 'undefined' ? null : new OffscreenCanvas(1, 1).getContext('2d');

function textWidth(text: string, size: number, weight: number) {
  if (!pen) return Math.ceil(text.length * size * 0.6);
  pen.font = `${weight} ${size}px ${fontFamily}`;
  return Math.ceil(pen.measureText(text).width);
}

function headline({ properties }: KnowledgeEntity) {
  if (!properties) return '';
  const { label, purpose, description } = properties;
  const values = [label, purpose, description, ...Object.values(properties)];
  return values.find((value) => typeof value === 'string') ?? '';
}

export function recordsFor(view: View) {
  const { graph, entity_ids: terms } = view;
  const schema = view.ontologies[graph.ontology];
  const types = Object.keys(schema?.types ?? {});
  const notes = new Set<string>();
  for (const { target } of view.notes) {
    if ('concept' in target) notes.add(target.concept);
    if ('assertion' in target) notes.add(target.assertion);
  }
  const stale = new Set(view.stale);
  const edges = relationships(view);
  const groups = groupsFor(view, edges);
  const entities = Object.entries(graph.entities).flatMap(([name, entity]) => {
    const id = terms[name];
    if (!id) return [];
    const detail = headline(entity);
    const order = types.indexOf(entity.type);
    return [
      {
        id,
        name,
        container: groups.get(name),
        type: entity.type,
        order,
        detail,
        note: notes.has(id),
      },
    ];
  });
  const links = edges.map((edge) => ({
    ...edge,
    note: notes.has(edge.id),
    stale: stale.has(edge.id),
  }));
  return { entities, links };
}

export type Records = ReturnType<typeof recordsFor>;

function card({ name, type, note, detail }: Records['entities'][number], compact: boolean) {
  const title = textWidth(name, 15, 650);
  const heading = textWidth(type, 12, 600) + 19 + (note ? 19 : 0);
  const padding = compact ? 20 : 26;
  const min = compact ? 84 : detail ? 164 : 120;
  const width = Math.min(compact ? 176 : 256, Math.max(min, Math.max(heading, title) + padding));
  const content = width - padding;
  let height = compact ? 50 : 57;
  if (title > content) height += 18;
  if (!compact && detail) height += textWidth(detail, 12, 400) > content ? 33 : 18;
  return { width, height };
}

function caption({ pairs, roles }: Records['links'][number], compact: boolean) {
  // Keep the first qualifier beside a mapping, even for long parallel lists.
  const limit = compact ? 1 : roles.length ? 2 : 3;
  const lines = pairs
    .slice(0, limit)
    .map((pair, i) =>
      i === limit - 1 && pairs.length > limit ? `${pair} +${pairs.length - limit}` : pair,
    );
  return lines.concat(roles.slice(0, pairs.length ? 1 : 2));
}

function arrange({ entities, links }: Records, direction: 'LR' | 'TB', compact: boolean) {
  const graph = new dagre.graphlib.Graph({ multigraph: true, compound: true });
  const margin = compact ? 12 : 20;
  graph.setGraph({
    rankdir: direction,
    ranksep: compact ? 32 : 40,
    nodesep: compact ? 16 : 24,
    edgesep: compact ? 14 : 20,
    marginx: margin,
    marginy: margin,
  });
  for (const node of entities) graph.setNode(node.id, card(node, compact));
  const edges = links.map((edge) => ({ ...edge, lines: caption(edge, compact) }));
  for (const { from, to, text, id, lines, note, stale } of edges) {
    const longest = Math.max(
      textWidth(text, 13, 600),
      ...lines.map((line) => textWidth(line, 12, 500)),
    );
    const icons = Number(note) + Number(stale);
    const width = Math.min(compact ? 162 : 224, longest + 16) + icons * 17;
    const height = 24 + 16 * lines.length;
    graph.setEdge(from, to, { width, height, labelpos: 'c' }, id);
  }
  const frames = place(graph, entities);
  return {
    frames,
    compact,
    width: graph.graph().width ?? 0,
    height: graph.graph().height ?? 0,
    nodes: entities.map((node) => ({ ...node, box: graph.node(node.id) })),
    edges: edges.map((edge) => {
      const line = graph.edge(edge.from, edge.to, edge.id);
      const box = line as { points: Point[] } & Point & { width: number };
      return { ...edge, box };
    }),
  };
}

export function diagrams(records: Records) {
  const choices = (compact: boolean) =>
    [arrange(records, 'LR', compact), arrange(records, 'TB', compact)] as const;
  const full = choices(false);
  let compact: ReturnType<typeof choices> | undefined;
  return (width: number, height: number) => {
    const fit = (layout: ReturnType<typeof arrange>) =>
      Math.min(width / layout.width, height / layout.height);
    const best = ([across, down]: ReturnType<typeof choices>) =>
      fit(across) >= fit(down) ? across : down;
    const layout = best(full);
    if (!width || !height || fit(layout) >= 0.9) return layout;
    compact ??= choices(true);
    const smaller = best(compact);
    return fit(smaller) > fit(layout) ? smaller : layout;
  };
}

export type Diagram = ReturnType<typeof arrange>;

// Keep the first and last segment on the perimeter, including self-references.
export function route(points: Point[]) {
  const [first, ...rest] = points;
  if (!first) return '';
  let path = `M ${first.x} ${first.y}`;
  rest.forEach(({ x, y }, i) => {
    const next = rest[i + 1];
    if (!next) path += ` L ${x} ${y}`;
    else path += ` Q ${x} ${y} ${(x + next.x) / 2} ${(y + next.y) / 2}`;
  });
  return path;
}
