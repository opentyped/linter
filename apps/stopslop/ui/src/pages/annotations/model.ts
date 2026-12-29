import { trackedIssue, validLine } from '@/_components/path/model';
import {
  type Annotation as SavedAnnotation,
  type AnnotationInput,
  createAnnotation,
  putAnnotation,
} from '@/api/http';
import { sourceRevisionParam } from '@/api/routes';

export type Annotation = SavedAnnotation & { unavailable?: boolean };

export type Mode = 'workspace' | 'read' | 'save' | 'delete';

type Target = Pick<Annotation, 'path' | 'scope' | 'start_line' | 'end_line'>;

export type Draft = Target & Pick<Annotation, 'group' | 'note' | 'workflow_id'>;

export const lineFields = {
  start: 'start_line',
  end: 'end_line',
} as const satisfies Record<string, keyof AnnotationInput>;

export type Session = {
  draft: Draft;
  initial: Draft;
  base?: Annotation;
  linkedRevision?: string;
};

export function scopeOf(value?: string | null) {
  return value === 'file' || value === 'directory' ? value : 'lines';
}

export function start(run?: number, params = new URLSearchParams()): Session {
  const scope = scopeOf(params.get('scope'));
  const draft: Draft = {
    group: '',
    note: '',
    path: params.get('path') ?? '',
    scope,
    ...(scope === 'lines' && {
      start_line: Number(params.get(lineFields.start) ?? 1) || 0,
      end_line: params.has(lineFields.end) ? Number(params.get(lineFields.end)) || 0 : null,
    }),
    workflow_id: run ?? null,
  };
  return { draft, initial: draft, linkedRevision: params.get(sourceRevisionParam) ?? undefined };
}

export function edit(base: Annotation): Session {
  const { group, note, path, workflow_id } = base;
  const scope = scopeOf(base.scope);
  const draft: Draft = {
    group,
    note,
    path,
    scope,
    workflow_id,
    ...(scope === 'lines' && { start_line: base.start_line, end_line: base.end_line }),
  };
  return { draft, initial: draft, base };
}

export function dirty({ initial, draft }: Session) {
  return (Object.keys(initial) as (keyof Draft)[]).some((key) => initial[key] !== draft[key]);
}

export function linesOf(target: Target) {
  if (scopeOf(target.scope) !== 'lines') return;
  const start = target.start_line ?? 0;
  return { start, end: target.end_line ?? start };
}

export function locationOf(target: Target, compact = false) {
  const path = compact ? (target.path.split('/').at(-1) ?? target.path) : target.path;
  const range = linesOf(target);
  if (!range) {
    if (target.scope === 'file') return `File · ${path}`;
    return path === '.' ? 'Directory · . (project root)' : `Directory · ${path}`;
  }
  const end = range.end !== range.start ? `–${range.end}` : '';
  return `${path}${compact ? ' · ' : ':'}${range.start}${end}`;
}

export function pathError({ path, scope }: Pick<Target, 'path' | 'scope'>) {
  return trackedIssue(path, scope === 'directory' ? 'directory' : 'file');
}

export function rangeError(target: Target) {
  const range = linesOf(target);
  if (!range) return;
  if (!validLine(range.start)) return 'Start line must be a positive whole number.';
  if (!validLine(range.end) || range.end < range.start)
    return 'End line must be a whole number at or after the start.';
}

export function textError({ group, note }: Draft) {
  if (!group.trim() || Array.from(group.trim()).length > 80 || /[\p{Cc}\p{Zl}\p{Zp}]/u.test(group))
    return 'Use a single-line group name of 1–80 characters without control characters.';
  if (!note.trim() || note.includes('\0') || Array.from(note.trim()).length > 4000)
    return 'Enter a note of 1–4,000 characters.';
}

export function save({ draft, base }: Session, source_revision: string) {
  const range = linesOf(draft);
  const input: AnnotationInput = {
    path: draft.path,
    workflow_id: draft.workflow_id,
    group: draft.group.trim(),
    note: draft.note.trim(),
    ...(range ? { start_line: range.start, end_line: range.end } : { scope: draft.scope }),
    source_revision,
  };
  return base
    ? putAnnotation(base.id, { ...input, revision: base.revision })
    : createAnnotation(input);
}
