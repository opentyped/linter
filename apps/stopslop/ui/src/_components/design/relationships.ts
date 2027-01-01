import { createElement } from 'react';

import type { KnowledgeView, OntologyRelation, Schema } from '@/api/http';

import { normalized } from './ontology';

export const descriptive = 'descriptive';

const verbs = {
  required: 'must',
  prohibited: 'must not',
  permitted: 'may',
  descriptive: '',
};

function label({ triple, proposal }: Schema['Assertion'], present?: string | null) {
  const prefix = proposal ? 'Draft' : verbs[triple.mode ?? descriptive];
  if (prefix || triple.negative) {
    return [prefix, triple.negative && 'not', triple.predicate].filter(Boolean).join(' ');
  }
  return present ?? triple.predicate;
}

function valueText(value: unknown) {
  return Array.isArray(value) ? value.join(', ') || 'None' : String(value);
}

export function propertyValue(value: unknown) {
  if (!Array.isArray(value) || value.length < 3) return valueText(value);
  return createElement(
    'ol',
    null,
    value.map((item, index) => createElement('li', { key: index }, String(item))),
  );
}

function orderedRoles({ triple }: Schema['Assertion'], rule?: OntologyRelation) {
  const roles = Object.entries(triple.roles ?? {});
  const order = new Map(Object.keys(rule?.roles ?? {}).map((role, index) => [role, index]));
  const rank = (role: string) => order.get(role) ?? order.size;
  return roles.sort(([a], [b]) => rank(a) - rank(b));
}

export function roleLabels(claim: Schema['Assertion'], rule?: OntologyRelation) {
  return orderedRoles(claim, rule).map(
    ([role, value]) => `${role.replaceAll('_', ' ')} = ${valueText(value)}`,
  );
}

// Either list can declare the length constraint. Only the endpoints give it direction.
function mapping(values: Map<string, unknown>, fields: OntologyRelation['roles'] = {}) {
  const selects = (name: string, side: 'from' | 'to') =>
    fields[name]?.values_from?.startsWith(side + '.');
  for (const [name, field] of Object.entries(fields)) {
    const other = field.same_length_as;
    if (!other) continue;
    const [from, to] = selects(name, 'from') ? [name, other] : [other, name];
    if (!selects(from, 'from') || !selects(to, 'to')) continue;
    const source = values.get(from);
    const target = values.get(to);
    if (
      !Array.isArray(source) ||
      !Array.isArray(target) ||
      !source.length ||
      source.length !== target.length
    )
      continue;
    values.delete(from);
    values.delete(to);
    return source.map((item, i) => `${String(item)} → ${String(target[i])}`);
  }
  return [];
}

function summary(claim: Schema['Assertion'], rule?: OntologyRelation) {
  const values = new Map(orderedRoles(claim, rule));
  const pairs = mapping(values, rule?.roles);
  const roles = [...values].map(([name, value]) => {
    const key = name.replace(/^on_/, '').replaceAll('_', ' ');
    const text =
      Array.isArray(value) && value.length > 2
        ? `${value.slice(0, 2).join(', ')} +${value.length - 2}`
        : valueText(value);
    return values.size === 1 && rule?.roles?.[name]?.values_from ? text : `${key} ${text}`;
  });
  return { pairs, roles, attributes: Object.fromEntries(values) };
}

/** A claim can spell a noun differently from its declared entity. Match concrete IDs. */
export function relationships(
  view: KnowledgeView,
  entries = Object.entries(view.graph.assertions),
) {
  const { graph, entity_ids: ids, ontologies } = view;
  const definition = ontologies[graph.ontology];
  const types = new Map(
    Object.entries(graph.entities).map(([name, entity]) => [ids[name], entity.type]),
  );
  return entries.flatMap(([id, claim]) => {
    const [from, , to] = view.terms[id] ?? [];
    if (!from || !to) return [];
    const subject = types.get(from);
    const object = types.get(to);
    if (!subject || !object) return [];
    const verb = normalized(claim.triple.predicate);
    const rule = definition?.relations.find(
      (r) => r.from === subject && r.to === object && r.verb === verb,
    );
    return [
      {
        id,
        from,
        to,
        claim,
        signature: rule,
        text: label(claim, rule?.label),
        ...summary(claim, rule),
      },
    ];
  });
}

export type Relationship = ReturnType<typeof relationships>[number];

/** A proposed, conditional or normative claim cannot establish containment or a stored link. */
export function isUnconditionalClaim({ claim }: Relationship) {
  const { mode = descriptive, negative } = claim.triple;
  return mode === descriptive && !negative && !claim.proposal && !claim.rule;
}
