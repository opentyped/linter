import { trimWhitespace } from '@/_components/markdown/whitespace';
import {
  applyRun,
  deleteCatalogItem,
  getCatalog,
  type Kind,
  markRun,
  rawTool,
  saveCatalogItem,
  type Schema,
  startRun,
} from '@/api/http';

import { consolidation, doneStub, exampleStub, needsDesigner, taskSections } from './task';

export type Skill = Schema['Skill'];

export type Task = Schema['Task'];

export type Step = Schema['Step'];

export type Workflow = Schema['Workflow'];

export type Item = Schema['Item'];

export type RunSummary = Schema['RunSummary'];

export type Run = Schema['Run'];

export type Catalog = Schema['Catalog'];

export type { Kind } from '@/api/http';

export type Document = Schema['Definition'];

export type Progress = Schema['Mark'];

export const completedAssignments = 'Completed assignments';

export const runAnnotationsLabel = 'Run annotations';

export const reviewTasks = { goal: 'design/goal', priorities: 'design/priorities' } as const;

// The catalog carries delegation only. These exceptions follow design::sequential
// and instruction::operation for drafts, which may be incomplete for preview.
const orderedTasks = new Set([
  'describe/requirements',
  'design/domains',
  'design/responsibilities',
  'design/architecture',
  'evaluate/alternatives',
  'design/solution',
  'design/interfaces',
  'evaluate/outline',
  'evaluate/report',
  'design/interview',
  'describe/inventory',
  reviewTasks.priorities,
  reviewTasks.goal,
  'evaluate/evidence',
  'design/approval',
  consolidation,
]);

export function parallelTasks(workflow: string, tasks: Task[]) {
  const setupOrScope = /^(?:start_new|start_existing|scope)$/.test(workflow);
  return tasks.filter(
    ({ id, delegate }) =>
      delegate &&
      !needsDesigner(id) &&
      !orderedTasks.has(id) &&
      !id.startsWith('change/') &&
      !(setupOrScope && (id === 'design/specification' || id === 'evaluate/compliance')),
  );
}

export type Mark = Progress['status'];

export function blank(kind: Kind, group = ''): Document {
  const id = group ? group + '/' : '';
  if (kind === 'skill') return { id, body: '' };
  if (kind === 'task')
    return {
      id,
      description: '',
      when: '',
      goal: '',
      done: doneStub,
      example: exampleStub,
      skills: [],
      delegate: false,
    };
  return { id, description: '', steps: [{ name: '', tasks: [] }] };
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

export function finished(item: Pick<Item, 'status'>) {
  return item.status === 'done' || item.status === 'skipped';
}

export function current(run: Run) {
  return run.items.find((item) => !finished(item));
}

export function readyTasks(run: Run) {
  if (run.superseded_by !== undefined) return [];
  const { ready } = run;
  if (ready) return run.items.filter((item) => ready.includes(item.position) && !finished(item));
  const next = current(run);
  return next ? [next] : [];
}

export { getCatalog as readCatalog };

export const catalogSearch = 'catalog_search';

export const catalogPlaceholder = 'Search by ID or description';

export const previousRunLabel = 'Previous run #';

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

type DefinitionChange = { save: Document } | { remove: string };

export async function writeDefinition(catalog: Catalog, kind: Kind, change: DefinitionChange) {
  const id = 'remove' in change ? change.remove : change.save.id;
  const others = records(catalog, kind).filter((item) => item.id !== id);
  const key = collection[kind];
  if ('remove' in change) {
    await deleteCatalogItem(kind, id);
    return { data: { ...catalog, [key]: others }, saved: undefined };
  }
  const saved = await saveCatalogItem(kind, change.save);
  const items = [saved, ...others].sort((a, b) => a.id.localeCompare(b.id));
  return { data: { ...catalog, [key]: items }, saved };
}

export function proposalFor(run: Run, item: Item) {
  const prior = run.items.filter((i) => i.position < item.position && i.status === 'done');
  const proposal = prior.findLast((i) => i.operation === 'proposal');
  const approved =
    !!proposal?.note.trim() &&
    prior.some(
      (i) => i.operation === 'approval' && i.position > proposal.position && i.note.trim(),
    );
  const text = proposal?.note;
  if (item.status === 'blocked')
    return { text, refusal: 'Mark this task active before applying the specification.' };
  if (!approved) return { text, refusal: 'The proposed specification needs human approval.' };
  return { text };
}

export function approvalFor(run: Run, item: Item) {
  if (item.operation !== 'approval') return;

  function completedNote(id: string) {
    const note = run.items.findLast(
      (step) => step.position < item.position && step.status === 'done' && step.task.id === id,
    )?.note;
    return note && trimWhitespace(note) ? note : undefined;
  }

  const goal = completedNote(reviewTasks.goal);
  if (run.name === 'scope' && run.items.some((step) => step.task.id === reviewTasks.priorities)) {
    const priorities = completedNote(reviewTasks.priorities);
    return { kind: 'scope', goal, priorities, ready: !!goal && !!priorities } as const;
  }
  if (run.items.some((step) => step.operation === 'proposal')) {
    const { text } = proposalFor(run, item);
    return { kind: 'setup', goal, specification: text, ready: !!text?.trim() } as const;
  }
  return { kind: 'task', ready: true } as const;
}

export type RunCommand =
  | { action: 'start'; body: Schema['Start'] }
  | { action: 'mark'; body: Progress }
  | { action: 'apply'; body: Schema['Apply'] };

export function executeRun({ action, body }: RunCommand) {
  if (action === 'start') return startRun(body);
  if (action === 'mark') return markRun(body);
  return applyRun(body);
}
