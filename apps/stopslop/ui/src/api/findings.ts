import { sourceText, sourceWindow } from './code';
import { createSelection, getArchitecture } from './http';
import type { Problem } from './index';

export const specPath = '.stopslop/stopslop.spec';

export type Located = Problem & { line: number; revision: string };

export function canPreview(problem: Problem): problem is Located {
  return (
    problem.line !== null &&
    Number.isSafeInteger(problem.line) &&
    problem.line > 0 &&
    !!problem.revision?.trim()
  );
}

export function locationOf({ path, line }: Pick<Problem, 'line' | 'path'>) {
  return line ? `${path}:${line}` : path;
}

const context = 8;

// The project spec can be ignored by Git. Only the architecture API reads it.
async function specContext(target: string, focus: number, signal: AbortSignal) {
  const { spec, specRevision } = await getArchitecture(signal);
  const line = Math.max(1, focus - context);
  const lines = spec ? sourceText(spec).split(/\r?\n/) : [];
  const excerpt = lines.slice(line - 1, focus + context);
  if (excerpt.at(-1) === '') excerpt.push('');
  return { target, line, source: excerpt.join('\n'), revision: specRevision };
}

export async function sourceContext(problem: Located, signal: AbortSignal) {
  const { path, line, revision } = problem;
  const target = locationOf(problem);
  const excerpt =
    path === specPath
      ? await specContext(target, line, signal)
      : (await createSelection({ code_expand: { targets: [target], context } }, signal)).files[0]
          ?.items[0];
  if (excerpt?.target === target && excerpt.revision !== revision) {
    throw new Error('This file changed since the last check. Recheck to see the current issues.');
  }
  if (
    excerpt?.target !== target ||
    !excerpt.line ||
    !excerpt.source ||
    sourceWindow(excerpt).focus === undefined
  ) {
    throw new Error(`No source available for ${target}`);
  }
  return excerpt;
}
