import {
  applyRun,
  deleteCatalogItem,
  getCatalog,
  type Kind,
  markRun,
  saveCatalogItem,
  type Schema,
  startRun,
} from '@/api/http';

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

export type Mark = Progress['status'];

export const exampleLabels = ['- **Input**', '- **Action**', '- **Result**'] as const;

export const exampleStub = exampleLabels.map((label) => label + ' ').join('\n');

export function blank(kind: Kind, group = ''): Document {
  const id = group ? group + '/' : '';
  if (kind === 'skill') return { id, body: '' };
  if (kind === 'task')
    return {
      id,
      description: '',
      when: '',
      goal: '',
      done: '',
      example: exampleStub,
      skills: [],
      delegate: false,
    };
  return { id, description: '', steps: [{ name: '', tasks: [] }] };
}

export { workflowsLink, runLink } from '@/api/routes';

export const part = /^[a-z0-9_-]+$/;

export function validId(id: string, kind: Kind) {
  const parts = id.split('/');
  return parts.length === (kind === 'workflow' ? 1 : 2) && parts.every((x) => part.test(x));
}

export function taskInstructions(task: Task) {
  const parts = ['## When', task.when, '## Instructions', task.goal, '## Done when', task.done];
  if (task.example) parts.push('## Worked example', task.example);
  return parts.join('\n\n');
}

export function current(run: Run) {
  return run.items.find((item) => item.status !== 'done' && item.status !== 'skipped');
}

export { getCatalog as readCatalog };

const collection = { skill: 'skills', task: 'tasks', workflow: 'workflows' } as const;

export function records(catalog: Catalog, kind: Kind) {
  return catalog[collection[kind]];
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
  return { text: proposal?.note, approved };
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
