import { normalized } from '@/_components/design/ontology';
import type { EntityType, OntologyRelation, Schema } from '@/api/http';

type Model = Schema['Ontology'];

export type Property = Schema['OntologyProperty'];

// Keep independent rows until every key is valid, including while swapping names.
export type Field = { id: number; name: string; value: Property; choicesText?: string };

export type Entity = Omit<EntityType, 'properties'> & { properties: Field[] };

export type Relation = Omit<OntologyRelation, 'roles'> & { id: number; roles: Field[] };

export type Draft = Omit<Model, 'types' | 'relations'> & {
  types: Record<string, Entity>;
  relations: Relation[];
};

function rows(fields: Record<string, Property> = {}): Field[] {
  return Object.entries(fields).map(([name, value], id) => ({ id, name, value }));
}

export function startDraft(model?: Model): Draft {
  if (!model) return { description: '', construction: '', types: {}, relations: [] };
  const types = Object.entries(model.types).map(
    ([name, spec]) => [name, { ...spec, properties: rows(spec.properties) }] as const,
  );
  const relations = model.relations.map((r, id) => ({ ...r, id, roles: rows(r.roles) }));
  return { ...model, types: Object.fromEntries(types), relations };
}

export type FieldGroup = { noun: 'property' | 'field'; fields: Field[]; lists: string[] };

function lists(fields: Field[] = []) {
  return fields
    .filter((row) => row.value.kind === 'list')
    .map((row) => row.name.trim())
    .filter(Boolean);
}

export function propertiesOf({ properties }: Entity): FieldGroup {
  return { noun: 'property', fields: properties, lists: lists(properties) };
}

export function rolesOf({ types }: Draft, { from, to, roles }: Relation): FieldGroup {
  // On a relationship, from.* and to.* always resolve against the endpoints.
  const sources = [
    ...lists(roles).filter((name) => !/^(from|to)\./.test(name)),
    ...lists(types[from]?.properties).map((name) => 'from.' + name),
    ...lists(types[to]?.properties).map((name) => 'to.' + name),
  ];
  return { noun: 'field', fields: roles, lists: sources };
}

export function sourcesFor(group: FieldGroup, row: Field) {
  return [...new Set(group.lists)].filter((source) => source !== row.name.trim());
}

// Keep the original choices verbatim until edited. Changing kinds and back
// should also restore the previous constraints until the user saves.
export function fieldValue({ value, choicesText }: Field): Property {
  const result = { ...value };
  if (result.description?.trim() === '') delete result.description;
  if (value.kind !== 'list') delete result.same_length_as;
  if (value.kind !== 'list' && value.kind !== 'text') delete result.values_from;
  if (value.kind !== 'text') delete result.choices;
  else if (choicesText !== undefined && choicesText !== value.choices?.join('\n')) {
    const choices = choicesText
      .split('\n')
      .map((line) => line.trim())
      .filter(Boolean);
    if (choices.length) result.choices = choices;
    else delete result.choices;
  }
  return result;
}

export function fieldErrors(row: Field, group: FieldGroup) {
  const name = row.name.trim();
  const duplicate = group.fields.some((f) => f.id !== row.id && f.name.trim() === name);
  const value = fieldValue(row);
  const options = value.choices ?? [];
  const sources = sourcesFor(group, row);

  function missing(source?: string | null) {
    if (source && !sources.includes(source))
      return `“${source}” is unavailable. Choose another list or clear this rule.`;
  }

  return {
    name: !name
      ? `Enter a ${group.noun} name.`
      : duplicate
        ? `This ${group.noun} already exists.`
        : undefined,
    choices: new Set(options).size !== options.length ? 'Use each choice only once.' : undefined,
    values_from: missing(value.values_from),
    same_length_as: missing(value.same_length_as),
  };
}

function fieldMap(fields: Field[]) {
  if (!fields.length) return undefined;
  return Object.fromEntries(fields.map((row) => [row.name.trim(), fieldValue(row)]));
}

export type Issue = {
  error: string;
  chosen?: string;
  field?: number;
  at?: 'name' | 'purpose' | 'usage' | 'types' | 'type' | 'relations' | number;
};

function fieldIssue(chosen: string, group: FieldGroup): Issue | undefined {
  for (const row of group.fields) {
    const error = Object.values(fieldErrors(row, group)).find(Boolean);
    if (error) return { chosen, error, field: row.id };
  }
}

function prepareRelations(model: Draft): OntologyRelation[] | Issue {
  if (!model.relations.length)
    return { at: 'relations', error: 'Add at least one relationship before saving.' };
  const relations: OntologyRelation[] = [];
  const seen = new Set<string>();
  for (const relation of model.relations) {
    const { id, roles, ...signature } = relation;
    const { from, to } = signature;
    const verb = normalized(relation.verb);
    const location = { at: id, chosen: from };
    if (!from) return { ...location, error: 'Choose a source type.' };
    if (!verb) return { ...location, error: 'Enter a relationship verb.' };
    if (!to) return { ...location, error: 'Choose a target type.' };
    const key = JSON.stringify([from, verb, to]);
    if (seen.has(key)) return { ...location, error: `${from} → ${verb} → ${to} already exists.` };
    seen.add(key);
    const issue = fieldIssue(from, rolesOf(model, relation));
    if (issue) return { ...issue, at: id };
    if (signature.label != null) signature.label = signature.label.trim() || undefined;
    if (signature.description?.trim() === '') delete signature.description;
    relations.push({ ...signature, verb, roles: fieldMap(roles) });
  }
  return relations;
}

export function prepare(model: Draft): { definition: Model } | Issue {
  if (!model.description.trim())
    return { at: 'purpose', error: 'Describe the purpose of this ontology.' };
  if (!model.construction.trim())
    return { at: 'usage', error: 'Explain how to use this ontology.' };
  const types = Object.entries(model.types);
  if (!types.length)
    return { at: 'types', error: 'Add an entity type to define what a graph can contain.' };
  for (const [chosen, spec] of types) {
    if (!spec.description.trim())
      return { at: 'type', chosen, error: 'Describe ' + chosen + ' before saving.' };
    const issue = fieldIssue(chosen, propertiesOf(spec));
    if (issue) return issue;
  }
  const relations = prepareRelations(model);
  if ('error' in relations) return relations;
  const entries = types.map(
    ([name, { properties, ...spec }]) =>
      [name, { ...spec, properties: fieldMap(properties) }] as const,
  );
  return { definition: { ...model, relations, types: Object.fromEntries(entries) } };
}
