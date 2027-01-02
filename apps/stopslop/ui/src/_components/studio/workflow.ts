import {
  type Catalog,
  type Group,
  nameLimit,
  type Output,
  part,
  type Stage,
  type Task,
  type TaskRef,
  type Workflow,
} from './model';
import { checkoutChecks, requiresApproval } from './task';

export function coordinatorPosition(stage: Stage) {
  if (stage.groups.length < 2) return;
  return stage.groups.reduce((n, g) => n + g.tasks.length, 0);
}

export const coordinator = { role: 'coordinator', label: 'Lead review' } as const;

export function stageOutcome(stage: Stage) {
  if (!stage.groups.length) return 'Add a group to this stage.';
  if (stage.groups.length === 1) return 'The stage ends after the group’s last task.';
  return stage.consolidation === 'compare'
    ? 'The main agent compares the proposals, selects one and explains the choice.'
    : 'The main agent reviews the combined result and resolves conflicts.';
}

export function strategy(stage: Stage) {
  const count = stage.groups.length;
  return stage.consolidation === 'compare'
    ? `Choose 1 of ${count} groups`
    : `Combine ${count} groups`;
}

export const contextLabels = {
  project: 'Project files',
  blind: 'Brief only',
  report: 'Shared results',
};

export const contextDescriptions = {
  project: 'Source access in a checkout. Only tasks with write outputs can make changes.',
  blind: 'Only the requirements brief, assigned tasks and skills. No source access.',
  report: 'Group objective and shared results. No private request or project files.',
};

export function readableName(name: string) {
  const words = name.replace(/[-_/]+/gu, ' ').trim();
  return words.slice(0, 1).toUpperCase() + words.slice(1);
}

export function taskTitle(task: Task) {
  return task.title?.trim() ?? readableName(task.id);
}

export function stageTitle(stage: Stage) {
  return stage.title?.trim() ?? (readableName(stage.name) || 'New stage');
}

export function stagePurpose(stage: Stage) {
  return (
    stage.description?.trim() ??
    stage.groups
      .map((g) => g.objective.trim())
      .filter(Boolean)
      .join(' ')
  );
}

export function groupTitle(group: Group) {
  return group.name || 'Unnamed group';
}

export function taskId(ref: TaskRef) {
  return typeof ref === 'string' ? ref : ref.task;
}

export function localName(ref: TaskRef) {
  return typeof ref === 'string' ? ref : ref.as;
}

export function uniqueName(prefix: string, names: string[]) {
  let index = 1;
  while (names.includes(prefix + '-' + String(index))) index++;
  return prefix + '-' + String(index);
}

export function addTask(group: Group, id: string) {
  const names = group.tasks.map(localName);
  const ref = names.includes(id) ? { task: id, as: uniqueName('task', names) } : id;
  return { ...group, tasks: [...group.tasks, ref] };
}

// Publications belong to a task occurrence, including when its alias changes.
export function editTask(group: Group, index: number, alias?: string): Group {
  const ref = group.tasks[index];
  if (!ref) return group;
  const id = taskId(ref);
  const name = localName(ref);
  const tasks =
    alias === undefined
      ? group.tasks.toSpliced(index, 1)
      : group.tasks.with(index, alias ? { task: id, as: alias } : id);
  const publish = group.publish?.flatMap((key) => {
    if (!key.startsWith(name + '.')) return [key];
    return alias === undefined ? [] : [(alias || id) + key.slice(name.length)];
  });
  return { ...group, tasks, publish };
}

export function outputNames(group: Group, tasks: Task[]) {
  return group.tasks.flatMap((ref) => {
    const task = tasks.find((task) => task.id === taskId(ref));
    return Object.keys(task?.outputs ?? {}).map((key) => localName(ref) + '.' + key);
  });
}

function validName(name: string) {
  return part.test(name) && name.length <= nameLimit;
}

function needsCheckout({ type, verify = [] }: Output) {
  if (type !== 'data' && type !== 'text') return true;
  return checkoutChecks.some((check) => verify.includes(check));
}

function taskProblem(group: Group, ref: TaskRef, { tasks, bindings }: Catalog) {
  const id = taskId(ref);
  const task = tasks.find((task) => task.id === id);
  if (!task) return 'Missing task ' + id + '.';
  if (id === bindings.lead_review)
    return 'This task is reserved for lead review in stages with multiple groups.';
  if (typeof ref !== 'string' && !validName(ref.as))
    return 'Use lowercase letters, digits, - or _ in task aliases.';
  if (id === bindings.independent && (group.context !== 'blind' || group.tasks.length !== 1))
    return id + ' needs its own blind group.';
  if (
    group.context &&
    group.context !== 'project' &&
    Object.values(task.outputs).some(needsCheckout)
  )
    return id + ' needs project context.';
}

function invalidPath(path: string) {
  return (
    !path ||
    path.startsWith('/') ||
    path.includes('\\') ||
    path.split('/').some((part) => ['.', '..', '.git'].includes(part))
  );
}

function groupProblem(group: Group, catalog: Catalog) {
  if (!validName(group.name) || group.name === coordinator.role)
    return 'Choose a valid group name other than coordinator.';
  if (!group.objective.trim()) return 'Add a group objective.';
  if (!group.tasks.length) return 'Add a task.';
  if (group.scope?.some(invalidPath)) return 'Use project-relative globs, one per line.';
  if (new Set(group.tasks.map(localName)).size !== group.tasks.length)
    return 'Use distinct aliases for repeated tasks.';
  for (const ref of group.tasks) {
    const issue = taskProblem(group, ref, catalog);
    if (issue) return issue;
  }
  const outputs = new Set(outputNames(group, catalog.tasks));
  if (group.publish?.some((key) => !outputs.delete(key)))
    return 'Choose distinct outputs from this group.';
}

function stageProblem(stage: Stage, catalog: Catalog) {
  const { tasks, bindings } = catalog;
  if (!validName(stage.name)) return 'Use lowercase letters, digits, - or _ in stage IDs.';
  if (!stage.groups.length) return 'Add a group.';
  if (stage.consolidation === 'compare' && stage.groups.length < 2)
    return 'Compare needs two or more groups.';
  if (new Set(stage.groups.map((g) => g.name)).size !== stage.groups.length)
    return 'Use unique group names.';
  const ids = stage.groups.flatMap((g) => g.tasks.map(taskId));
  if (stage.when && !ids.includes(bindings.consent))
    return 'Conditional approval needs the ' + bindings.consent + ' task.';
  if (ids.length > 1 && tasks.some((task) => ids.includes(task.id) && requiresApproval(task)))
    return 'Put approval in its own stage.';
  for (const group of stage.groups) {
    const issue = groupProblem(group, catalog);
    if (issue) return [group.name, issue].filter(Boolean).join(' · ');
  }
}

export const policyChanged = 'policy_changed';

function approvalIssue(prior: Stage[], bindings: Catalog['bindings']) {
  const batches = prior.map((stage) => stage.groups.flatMap((group) => group.tasks.map(taskId)));
  if (batches.flat().includes(bindings.draft_goal))
    return 'Changes to the Goal always require approval.';
  if (batches.at(-1)?.filter((id) => id === bindings.propose_policy).length !== 1)
    return 'Place conditional approval directly after one policy proposal.';
}

export function stageIssue({ stages, description }: Workflow, catalog: Catalog) {
  if (!description.trim()) return 'Add a workflow description.';
  if (!stages.length) return 'Add a stage.';
  if (new Set(stages.map((stage) => stage.name)).size !== stages.length)
    return 'Use unique stage names.';
  for (const [i, stage] of stages.entries()) {
    const issue =
      stageProblem(stage, catalog) ??
      (stage.when === policyChanged
        ? approvalIssue(stages.slice(0, i), catalog.bindings)
        : undefined);
    if (issue) return 'Stage ' + String(i + 1) + ' · ' + issue;
  }
  return '';
}
