import { trimWhitespace, trimWhitespaceEnd } from '@/_components/markdown/whitespace';
import type { Schema } from '@/api/http';

export const instructionsLabel = 'Instructions';

export const agentLabel = 'Agent instructions';

export const changedAssignment = 'Assignment changed. Refresh run status.';

export const ownerApproval =
  'Only the owner can approve this proposal. Review every input before approving.';

export const checkoutChecks = ['source', 'coverage', 'architecture', 'build', 'tests'] as const;

export function requiresApproval(task: Schema['Task']) {
  return Object.values(task.outputs).some((output) => output.verify?.includes('approval'));
}

export function outputLabel(kind: string) {
  return kind === 'text' ? 'Markdown' : kind;
}

export function outputList(outputs: Schema['Task']['outputs']) {
  return Object.entries(outputs)
    .map(([name, output]) => {
      const format = [outputLabel(output.type), output.template, output.optional && 'optional']
        .filter(Boolean)
        .join(' · ');
      const checks = output.verify?.length ? ' · Checks · ' + output.verify.join(', ') : '';
      return `- \`${name}\` (${format}) — ${output.description}${checks}`;
    })
    .join('\n');
}

const doneLabels = ['- **Deliverable**', '- **Check**'] as const;
const exampleLabels = ['- **Input**', '- **Action**', '- **Result**'] as const;

export const doneStub = doneLabels.join(' \n') + ' ';

export const exampleStub = exampleLabels.join(' \n') + ' ';

export const exampleLabel = 'Worked example';

export const taskSections = [
  { key: 'when', label: 'When' },
  { key: 'instructions', label: instructionsLabel },
  { key: 'done', label: 'Done when', template: doneStub },
  { key: 'example', label: exampleLabel, template: exampleStub },
] as const;

export function taskInstructions(task: Schema['Task']) {
  return taskSections
    .filter(({ key }) => key !== 'example' || task.example)
    .map(({ key, label }) => '## ' + label + '\n\n' + task[key])
    .join('\n\n');
}

// Historic records can omit the worked example. Never backfill the stored task on read.
export function sectionText(
  task: Partial<Schema['Task']>,
  key: (typeof taskSections)[number]['key'],
) {
  return task[key] ?? '';
}

function bullets(text: string, labels: readonly string[]) {
  const lines = text
    .split('\n')
    .map((line) => trimWhitespaceEnd(line).replace(/^ {1,3}/u, ''))
    .filter(Boolean);
  if (
    lines
      .slice(labels.length)
      .every((line) => labels === exampleLabels && line.startsWith('|') && line.endsWith('|')) &&
    labels.every((label, i) => lines[i]?.startsWith(label + ' '))
  )
    return lines;
}

function validInput(line: string) {
  const input = line.slice(exampleLabels[0].length + 1);
  const file = /^`([^`]+)` /u.exec(input)?.[1];
  if (!file || file.startsWith('~/')) return false;
  if (/[\p{White_Space}\p{Cc}\\:*?#[\]{},<>|…]|\.{3}/u.test(file)) return false;
  return file.split('/').every((part) => part !== '' && part !== '.' && part !== '..');
}

const indent = 'Indent with 0–3 spaces (no tabs).';

export function taskIssue(task: Schema['Task']) {
  if (![task.description, task.when, task.instructions].every(trimWhitespace))
    return 'Complete the task description, When and Instructions.';
  if (!bullets(sectionText(task, 'done'), doneLabels))
    return `Use two Done when bullets in order (${doneLabels.join(', ')}), one per line. Name the output and how to verify it. ${indent}`;
  const text = sectionText(task, 'example');
  if (!trimWhitespace(text)) return 'This task needs a worked example.';
  const example = bullets(text, exampleLabels);
  if (!example)
    return `Use three worked example bullets in order (${exampleLabels.join(', ')}). ${indent} Start Input with a file in backticks and a concrete case.`;
  if (!validInput(example[0] ?? ''))
    return 'Start Input with one repository-relative file in backticks, then describe the case. For example, - **Input** `src/help.ts` opens a dialog.';
  return '';
}
