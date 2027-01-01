import {
  isUnconditionalClaim,
  type Relationship,
  relationships,
} from '@/_components/design/relationships';
import type { OntologyDisplay as Display, OntologyLink, OntologyRows } from '@/api/http';

import { groupsFor } from '../containers/layout';
import type { View } from '../model';

export type { Display };
type Values = Record<string, unknown>;
type Item = { id: string; name: string; type: string; properties: Values; container?: string };
type Related = { item: Item; link: Relationship };
type Diagram = { items: Map<string, Item>; cards: Map<string, Card>; display: Display };
type Row = {
  key: string;
  item?: Item;
  claim?: string;
  primary: boolean;
  implicit: boolean;
  markers: Map<string, boolean>;
};

export type Edge = {
  id: string;
  from: string;
  to: string;
  source: string[];
  target: string[];
  dashed: boolean;
  caption: string;
  title: string;
};

export type Card = Item & {
  list?: string;
  rows: Map<string, Row>;
  outgoing: Edge[];
  related: Related[];
};

function names(value: unknown): string[] {
  return Array.isArray(value)
    ? value.filter((name): name is string => typeof name === 'string')
    : [];
}

function text(values: Values, name?: string | null) {
  const value = name && values[name];
  return typeof value === 'string' ? value : '';
}

function row(key: string): Row {
  return { key, primary: false, implicit: false, markers: new Map() };
}

function cardFor(item: Item, display: Display, list?: string): Card {
  const keys = display.rows?.key;
  const rows = new Map<string, Row>();
  if (list) {
    for (const key of names(item.properties[list])) rows.set(key, row(key));
  }
  if (keys) {
    for (const key of names(item.properties[keys])) {
      const field = rows.get(key);
      if (field) field.primary = true;
    }
  }
  return { ...item, list, rows, outgoing: [], related: [] };
}

function addRow(card: Card, { item, link }: Related, rows: OntologyRows) {
  const key = text(link.claim.triple.roles ?? {}, rows.name) || item.name;
  const existing = card.rows.get(key);
  if (existing?.item) {
    card.related.push({ item, link });
    return;
  }
  const field = existing ?? row(key);
  field.item = item;
  field.claim = link.id;
  field.implicit = !!rows.implicit && item.properties[rows.implicit] === true;
  card.rows.set(key, field);
}

function endpoints(link: Relationship, card: Card, side: 'from' | 'to') {
  if (!card.list) return [];
  const list = side + '.' + card.list;
  const roles = link.claim.triple.roles ?? {};
  const fields = Object.entries(link.signature?.roles ?? {});
  return fields.flatMap(([name, field]) => {
    if (field.values_from !== list) return [];
    const value = roles[name];
    return typeof value === 'string' ? [value] : names(value);
  });
}

function connect(
  from: Card,
  to: Card,
  { link, style }: { link: Relationship; style: OntologyLink },
) {
  const source = endpoints(link, from, 'from');
  const target = endpoints(link, to, 'to');
  const { badge, label, dashed = false } = style;
  if (badge) {
    for (const name of source) from.rows.get(name)?.markers.set(badge, dashed);
    if (dashed) for (const name of target) to.rows.get(name)?.markers.set(badge, dashed);
  }
  const caption = text(link.claim.triple.roles ?? {}, style.caption);
  const endpoint = (card: Card, keys: string[]) =>
    keys.length ? card.name + ' (' + keys.join(', ') + ')' : card.name;
  const title = [label, endpoint(from, source) + ' → ' + endpoint(to, target), ...link.roles].join(
    ' · ',
  );
  from.outgoing.push({
    id: link.id,
    from: from.id,
    to: to.id,
    source,
    target,
    dashed,
    caption,
    title,
  });
}

function project(from: Card, related: Related, { cards, display }: Diagram) {
  const { item, link } = related;
  const relation = link.signature;
  const to = cards.get(item.id);
  if (relation && isUnconditionalClaim(link)) {
    const { rows, links = {} } = display;
    if (rows?.verb === relation.verb && rows.type === item.type) {
      addRow(from, related, rows);
      if (!to) return;
    }
    const style = Object.hasOwn(links, relation.verb) && links[relation.verb];
    if (to && style) connect(from, to, { link, style });
  }
  from.related.push(related);
}

function attach(diagram: Diagram, link: Relationship) {
  const { items, cards } = diagram;
  const source = items.get(link.from);
  const target = items.get(link.to);
  if (!source || !target) return;
  const from = cards.get(link.from);
  const to = cards.get(link.to);
  if (from) project(from, { item: target, link }, diagram);
  if (to && to !== from) to.related.push({ item: source, link });
}

function rowList(view: View, display: Display) {
  const { rows, card } = display;
  if (!rows?.name) return;
  const relation = view.ontologies[view.graph.ontology]?.relations.find(
    (r) => r.from === card && r.verb === rows.verb && r.to === rows.type,
  );
  const source = relation?.roles?.[rows.name]?.values_from;
  return source?.startsWith('from.') ? source.slice(5) : undefined;
}

function order(card: Card) {
  card.outgoing.sort(
    (a, b) => Number(a.dashed) - Number(b.dashed) || a.title.localeCompare(b.title),
  );
  for (const field of card.rows.values()) {
    if (!field.primary && ![...field.markers.values()].includes(false)) continue;
    for (const [label, dashed] of field.markers) {
      if (dashed) field.markers.delete(label);
    }
  }
  if (!card.list) card.rows = new Map([...card.rows].sort(([a], [b]) => a.localeCompare(b)));
}

// Layout and details are two views of the same records, including rows without a linked entity.
export function cardsFor(view: View, display: Display) {
  const links = relationships(view);
  const groups = groupsFor(view, links);
  const items = new Map<string, Item>();
  const cards = new Map<string, Card>();
  const list = rowList(view, display);
  for (const [name, entity] of Object.entries(view.graph.entities)) {
    const id = view.entity_ids[name];
    if (!id) continue;
    const item = {
      id,
      name,
      type: entity.type,
      properties: entity.properties ?? {},
      container: groups.get(name),
    };
    items.set(id, item);
    if (item.type === display.card) cards.set(id, cardFor(item, display, list));
  }
  const diagram = { items, cards, display };
  for (const link of links) attach(diagram, link);
  for (const card of cards.values()) order(card);
  return cards;
}
