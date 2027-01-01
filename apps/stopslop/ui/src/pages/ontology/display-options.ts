import { normalized } from '@/_components/design/ontology';
import type { OntologyDisplay as Display, OntologyLink, OntologyRows, Schema } from '@/api/http';

import type { Draft, Field, Property, Relation } from './model';

type Signature = Schema['OntologyGroup'];

export type Choice<T> = { options: T[]; value?: T | null; index: number; missing: boolean };

function choice<T extends string | Signature>(options: T[], value?: T | null): Choice<T> {
  const index = options.findIndex((option) =>
    typeof option === 'string' || typeof value === 'string'
      ? option === value
      : option.type === value?.type && option.verb === value.verb,
  );
  return { options, value, index, missing: !!value && index < 0 };
}

function names(fields: Field[], kind: Property['kind']) {
  return fields
    .filter((f) => f.value.kind === kind)
    .map((f) => f.name.trim())
    .filter(Boolean);
}

function rowOptions(properties: Field[], relation?: Relation, rows?: Display['rows']) {
  const lists = names(properties, 'list');
  const sources = new Map<string, string>();
  for (const { name, value } of relation?.roles ?? []) {
    if (value.kind !== 'text') continue;
    const list = lists.find((item) => value.values_from === 'from.' + item);
    if (list && name.trim()) sources.set(name.trim(), list);
  }
  const source = sources.get(rows?.name ?? '');
  const keys = source ? properties.filter((f) => f.value.values_from === source) : [];
  return {
    name: { ...choice([...sources.keys()], rows?.name), source },
    key: choice(names(keys, 'list'), rows?.key),
  };
}

function linkOptions(outgoing: Relation[], card: string, links: Display['links'] = {}) {
  const rules = new Map(outgoing.filter((r) => r.to === card).map((r) => [r.verb, r]));
  const selected = new Map(Object.entries(links));
  return [...new Set([...rules.keys(), ...selected.keys()])].map((verb) => {
    const rule = rules.get(verb);
    const link = selected.get(verb);
    const caption = choice(names(rule?.roles ?? [], 'text'), link?.caption);
    return { verb, link, caption, missing: !rule };
  });
}

// Offer the same trimmed fields and normalized verbs that prepare() will save.
export function displayOptions({ types, relations, display }: Draft) {
  const { card = '', rows, group_by, footer, links } = display ?? {};
  const cards = Object.keys(types);
  const properties = types[card]?.properties ?? [];
  const rules = relations
    .map((r) => ({ ...r, verb: normalized(r.verb) }))
    .filter((r) => r.verb && cards.includes(r.from) && cards.includes(r.to));
  const incoming = rules.filter((r) => r.to === card);
  const outgoing = rules.filter((r) => r.from === card);
  const row = choice(
    outgoing.map(({ to, verb }) => ({ type: to, verb })),
    rows,
  );
  const target = rows ? (types[rows.type]?.properties ?? []) : [];
  return {
    card: choice(cards, card),
    footer: choice(names(properties, 'text'), footer),
    group: choice(
      incoming.map(({ from, verb }) => ({ type: from, verb })),
      group_by,
    ),
    row,
    ...rowOptions(properties, outgoing[row.index], rows),
    detail: choice(names(target, 'text'), rows?.detail),
    implicit: choice(names(target, 'boolean'), rows?.implicit),
    links: linkOptions(outgoing, card, links),
  };
}

function cleanRows({ type, verb, name, key, detail, implicit }: OntologyRows) {
  const rows: OntologyRows = { type, verb };
  if (name) rows.name = name;
  if (key) rows.key = key;
  if (detail) rows.detail = detail;
  if (implicit) rows.implicit = implicit;
  return rows;
}

function cleanLink({ label, caption, badge, dashed }: OntologyLink) {
  const link: OntologyLink = { label: label.trim() };
  if (caption) link.caption = caption;
  if (badge?.trim()) link.badge = badge.trim();
  if (dashed) link.dashed = true;
  return link;
}

export function prepareDisplay(model: Draft, display: Display): Display | { error: string } {
  const { links, ...choices } = displayOptions(model);
  const { title, card, footer, group_by, rows, open_full_graph } = display;
  if (!title.trim()) return { error: 'Name the diagram button.' };
  if (
    Object.values(choices).some((c) => c.missing) ||
    links.some((l) => l.missing || l.caption.missing)
  )
    return { error: 'Replace or clear unavailable choices in Graph display.' };
  const result: Display = { title: title.trim(), card };
  if (open_full_graph) result.open_full_graph = true;
  if (footer) result.footer = footer;
  if (group_by) result.group_by = group_by;
  if (rows) result.rows = cleanRows(rows);
  const selected: [string, OntologyLink][] = [];
  for (const { verb, link } of links) {
    if (!link) continue;
    if (!link.label.trim()) return { error: 'Enter a legend label for “' + verb + '”.' };
    selected.push([verb, cleanLink(link)]);
  }
  if (selected.length) result.links = Object.fromEntries(selected);
  return result;
}
