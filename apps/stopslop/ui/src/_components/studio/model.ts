import { getCatalog, type Kind, rawTool, type Schema } from '@/api/http';

import { doneStub, exampleStub, taskSections } from './task';

export type Skill = Schema['Skill'];

export type Task = Schema['Task'];

export type Workflow = Schema['Workflow'];

export type Run = Schema['Run'];

export type RunSummary = Schema['RunSummary'];

export type Assignment = Schema['Assignment'];

export type Brief = Schema['Brief'];

export type Artifact = Schema['Artifact'];

export type TaskState = Schema['TaskState'];

export type StageState = Schema['StageState'];

export type Submission = Schema['Submission'];

export type Catalog = Schema['Catalog'];

export type { Kind } from '@/api/http';

export type Document = Schema['Definition'];

export type Stage = Workflow['stages'][number];

export type Group = Stage['groups'][number];

export type TaskRef = Group['tasks'][number];

export type Output = Task['outputs'][string];

export function isTask(value: Document): value is Task {
  return 'outputs' in value;
}

export function newGroup(name: string): Group {
  return { name, objective: '', context: 'project', tasks: [] };
}

export function newStage(name: string): Stage {
  return { name, groups: [newGroup('group-1')], consolidation: 'combine' };
}

export function blank(kind: Kind, group = ''): Document {
  const id = group ? group + '/' : '';
  if (kind === 'skill') return { id, body: '' };
  if (kind === 'task')
    return {
      id,
      description: '',
      when: '',
      instructions: '',
      done: doneStub,
      example: exampleStub,
      skills: [],
      outputs: {},
    };
  return { id, description: '', stages: [newStage('stage-1')] };
}

export { workflowsLink, runLink } from '@/api/routes';

export const nameLimit = 120;

export const part = /^[a-z0-9_-]+$/;

export function validId(id: string, kind: Kind) {
  const parts = id.split('/');
  return parts.length === (kind === 'workflow' ? 1 : 2) && parts.every((x) => part.test(x));
}

export function taskInstructions(task: Task) {
  return taskSections
    .filter(({ key }) => key !== 'example' || task.example)
    .map(({ key, label }) => '## ' + label + '\n\n' + task[key])
    .join('\n\n');
}

export async function readCatalog() {
  const catalog = await getCatalog();
  // Toggling Preload on and back off should leave the draft unchanged.
  for (const skill of catalog.skills) {
    if (skill.preload === false) delete skill.preload;
  }
  return catalog;
}

export const catalogSearch = 'catalog_search';

export const catalogPlaceholder = 'Search by ID or description';

export const searchByIntent = 'Search by intent';

type Match = {
  kind: Kind;
  id: string;
  description: string;
  excerpt?: string;
  skills?: string[];
};

export type CatalogResults = { ranking: 'hybrid' | 'text'; matches: Match[] };

function isMatch(value: unknown): value is Match {
  if (!value || typeof value !== 'object') return false;
  const { kind, id, description, excerpt, skills } = value as Partial<Match>;
  return (
    (kind === 'skill' || kind === 'task' || kind === 'workflow') &&
    typeof id === 'string' &&
    typeof description === 'string' &&
    (excerpt === undefined || typeof excerpt === 'string') &&
    (skills === undefined ||
      (Array.isArray(skills) && skills.every((id) => typeof id === 'string')))
  );
}

export function isCatalogResults(value: unknown): value is CatalogResults {
  return (
    !!value &&
    typeof value === 'object' &&
    'ranking' in value &&
    (value.ranking === 'hybrid' || value.ranking === 'text') &&
    'matches' in value &&
    Array.isArray(value.matches) &&
    value.matches.every(isMatch)
  );
}

export async function searchCatalog(kind: Kind, query: string, signal: AbortSignal) {
  const result: unknown = JSON.parse(await rawTool(catalogSearch, { kind, query }, signal));
  if (!isCatalogResults(result)) throw new Error('Invalid catalog search results');
  return result;
}

export function matchSummary({
  matches,
  ranking,
}: {
  matches: unknown[];
  ranking: CatalogResults['ranking'];
}) {
  const count = matches.length;
  const label = count === 1 ? '1 match' : `${count || 'No'} matches`;
  return label + ' · ' + ranking + ' ranking';
}

const collection = { skill: 'skills', task: 'tasks', workflow: 'workflows' } as const;

export function records(catalog: Catalog, kind: Kind) {
  return catalog[collection[kind]];
}

export function description(item: Document) {
  if ('description' in item) return item.description;
  const [heading = ''] = item.body.trimStart().split(/[\r\n]/, 1);
  return heading.replace(/^#{1,6}\s+/, '').trimEnd();
}

export function originOf(catalog: Catalog, kind: Kind, id: string) {
  return catalog.origins[kind + '/' + id];
}

export const originLabel = { builtin: 'Built-in', override: 'Override', project: 'Project' };
