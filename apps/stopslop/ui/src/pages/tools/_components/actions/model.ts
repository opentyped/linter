import type { Tool } from '@/api/http';
import { workflowTools } from '@/api/tools';

export type Submit = (args: Record<string, unknown>, onSuccess?: () => void) => void;

export type FormProps = { submit: Submit };

export type Controls = FormProps & { clear: () => void; revision: number };

export const catalogRead = 'catalog_read';

export const workflowOrder = Object.values(workflowTools);

export type WorkflowName = (typeof workflowOrder)[number];

export function isWorkflow(name: string): name is WorkflowName {
  return workflowOrder.some((tool) => tool === name);
}

export type Entry = { id: string; kind: string; description: string };

export function accepts(tool: Partial<Tool>, key: string) {
  return !!tool.inputSchema?.properties?.[key];
}
