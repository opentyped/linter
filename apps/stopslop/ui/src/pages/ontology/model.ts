import type { EntityType, OntologyRelation, Schema } from '@/api/http';

export type Model = Schema['Ontology'];

export type Property = Schema['OntologyProperty'];

// Keep independent rows until every key is valid, including while swapping names.
export type Field = { id: number; name: string; value: Property; choicesText?: string };

export type Entity = Omit<EntityType, 'properties'> & { properties: Field[] };

export type Relation = Omit<OntologyRelation, 'roles'> & { id: number; roles: Field[] };

export type Draft = Omit<Model, 'types' | 'relations'> & {
  types: Record<string, Entity>;
  relations: Relation[];
};
