import { withoutWhitespace } from '@/_components/markdown/whitespace';
import { type Item, reviewTasks, type Run } from '@/_components/studio/model';
import { sectionText, summaryFields } from '@/_components/studio/task';

export type Submit = (args: Record<string, unknown>, onSuccess?: () => void) => void;

export type FormProps = { submit: Submit };

export type Controls = FormProps & { clear: () => void; revision: number };

export type StepProps = FormProps & { run: Run; item: Item };

export function reviewRunLabel(id: number) {
  return `Review run #${id}`;
}

export function setupWorkflow(name: string) {
  return /^start_(?:new|existing)$/.test(name);
}

export function evidenceFields(run: Run, item: Item) {
  if (item.operation === 'proposal')
    return {
      label: 'Exact proposed stopslop.spec',
      helperText: 'Include the complete specification that will be reviewed for approval.',
    };
  if (
    item.task.id === reviewTasks.goal &&
    run.document_id &&
    (run.name === 'scope' || setupWorkflow(run.name))
  )
    return {
      label: 'Proposed Goal',
      helperText: 'Start with # Goal and fill out the current Goal template in Markdown.',
    };
  if (run.name === 'scope' && item.task.id === reviewTasks.priorities)
    return {
      label: 'Priorities and instructions',
      helperText: 'Include each decision and the exact instruction changes for approval.',
    };
  return summaryFields(item);
}

export function evidenceIssue(item: Item, note: string, status = 'done') {
  const text = withoutWhitespace(note);
  if (status && status !== 'active' && note && !text) return 'Enter evidence or a reason.';
  if (text && text === withoutWhitespace(sectionText(item.task, 'example')))
    return 'Describe what happened in this run. The worked example cannot serve as evidence.';
}

export const catalogRead = 'catalog_read';

export function workflowAction(name: string) {
  if (!name.startsWith('workflow_')) return;
  const action = name.slice('workflow_'.length);
  if (action === 'start' || action === 'status' || action === 'apply' || action === 'mark')
    return action;
}

export type WorkflowProps = FormProps & { name: NonNullable<ReturnType<typeof workflowAction>> };

export type Entry = { id: string; kind: string; description: string };

export type Brief = {
  run: number;
  name: string;
  mode: string;
  request: string;
  action: string;
  current?: Item;
  checklist: { position: number; stage: string; task: string; status: string; note: string }[];
};
