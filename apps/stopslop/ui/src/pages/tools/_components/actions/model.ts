import type { Item, Run } from '@/_components/studio/model';

export type Submit = (args: Record<string, unknown>, onSuccess?: () => void) => void;

export type FormProps = { submit: Submit };

export type Controls = FormProps & { clear: () => void; revision: number };

export type StepProps = FormProps & { run: Run; item: Item };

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
