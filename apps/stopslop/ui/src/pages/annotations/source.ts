import { sourceText, sourceWindow } from '@/api/code';
import { ApiError, createSelection, getAnnotationTarget } from '@/api/http';

const radius = 30;

export function sourceRevision(value: unknown) {
  return typeof value === 'string' && value.trim() ? value : undefined;
}

export async function verifyTarget(path: string, scope: 'file' | 'directory', signal: AbortSignal) {
  try {
    const target = await getAnnotationTarget(path, scope, signal);
    const revision = sourceRevision(target.source_revision);
    if (!revision || target.path !== path || target.scope !== scope)
      throw new Error('No verified revision for this target.');
    return { revision };
  } catch (error) {
    // Invalid input needs a correction. Unavailable targets can be retried in place.
    if (!(error instanceof ApiError)) throw error;
    if (error.kind === 'invalid_argument') return { issue: error.toString() };
    // The target label already shows this path. Keep other field diagnostics.
    const { kind, message, reason, details, status } = error;
    if (!details.fields) throw error;
    const fields = details.fields.filter((item) => item.field !== 'path' || item.message !== path);
    throw new ApiError({ kind, message, reason, details: { ...details, fields } }, status);
  }
}

async function excerpt(path: string, focus: number, signal: AbortSignal, context = radius) {
  const target = `${path}:${focus}`;
  const { files } = await createSelection({ code_expand: { targets: [target], context } }, signal);
  const item = files.find((file) => file.path === path)?.items.find((row) => row.target === target);
  if (!item?.line || !item.source || !item.revision?.trim())
    throw new Error(`No verified source available for ${target}.`);
  const window = sourceWindow(item);
  const last = item.line + window.count - 1;
  if (window.focus === undefined || (item.end_line ?? last) !== last)
    throw new Error(`Invalid source range for ${target}.`);
  return { target, line: item.line, source: item.source, revision: item.revision, last };
}

type Excerpt = Awaited<ReturnType<typeof excerpt>>;

export type Preview = { first: Excerpt; last?: Excerpt };

function join(first: Excerpt, last: Excerpt): Preview {
  if (first.revision !== last.revision)
    throw new Error('The file changed while loading. Reload the source.');
  if (first.last + 1 < last.line) return { first, last };
  const tail = last.source.split('\n').slice(first.last + 1 - last.line);
  const source = [sourceText(first.source), ...tail].join('\n');
  return { first: { ...first, source, last: last.last } };
}

// Verify both endpoints even when the range exceeds the API's context limit.
export async function preview(
  path: string,
  start: number,
  end: number,
  signal: AbortSignal,
): Promise<Preview> {
  const first = await excerpt(path, start, signal, Math.min(radius, end - start + 8));
  if (end <= first.last) return { first };
  if (end <= start + radius) throw new Error(`No such line: ${path}:${end}`);
  return join(first, await excerpt(path, end, signal));
}

export async function extend(path: string, { first, last }: Preview, signal: AbortSignal) {
  if (!last) return { first };
  const next = await excerpt(path, first.last + 1 + radius, signal);
  if (next.line !== first.last + 1) throw new Error('Missing lines in source preview.');
  return join(join(first, next).first, last);
}
