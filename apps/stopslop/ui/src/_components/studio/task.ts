import { trimWhitespace, trimWhitespaceEnd } from '@/_components/markdown/whitespace';
import type { Schema } from '@/api/http';

export function needsDesigner(id: string) {
  return id === 'design/independent' || id === 'design/concepts';
}

export const consolidation = 'evaluate/consolidation';

const summaryLabels = ['Decision:', 'Action:', 'Next:'];

export function summaryFields(item: Schema['Item']) {
  if (item.task.id !== consolidation) return;
  return {
    label: 'Coordinator summary',
    minRows: 3,
    placeholder: summaryLabels.join(' …\n') + ' …',
    helperText:
      'To finish this stage, fill in Decision, Action and Next on three consecutive lines.',
  };
}

export function canMark(item: Schema['Item'], status: string, note: string) {
  if (status === 'active') return item.status !== 'active';
  const text = trimWhitespace(note);
  if (!status || !text) return false;
  if (status !== 'done' || item.task.id !== consolidation) return true;
  const lines = text.split('\n').map(trimWhitespace);
  return (
    lines.length === summaryLabels.length &&
    summaryLabels.every((label, index) => {
      const line = lines[index];
      return line?.startsWith(label) && trimWhitespace(line.slice(label.length));
    })
  );
}

const doneLabels = ['- **Deliverable**', '- **Check**'] as const;
const exampleLabels = ['- **Input**', '- **Action**', '- **Result**'] as const;

export const doneStub = doneLabels.join(' \n') + ' ';

export const exampleStub = exampleLabels.join(' \n') + ' ';

export const taskSections = [
  { key: 'when', label: 'When' },
  { key: 'goal', label: 'Instructions' },
  { key: 'done', label: 'Done when', template: doneStub },
  { key: 'example', label: 'Worked example', template: exampleStub },
] as const;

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
    lines.length === labels.length &&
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
  if (![task.description, task.when, task.goal].every(trimWhitespace))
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
