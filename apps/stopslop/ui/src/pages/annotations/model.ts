import { type Annotation, type AnnotationInput, createAnnotation, putAnnotation } from '@/api/http';
import { sourceRevisionParam } from '@/api/routes';

export type { Annotation };

export type Mode = 'workspace' | 'read' | 'save' | 'delete';

export type Draft = Pick<Annotation, 'group' | 'note' | 'path' | 'start_line' | 'workflow_id'> & {
  end_line: number | null;
};

type Range = Pick<Draft, 'path' | 'start_line' | 'end_line'>;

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

export function start(run?: number, params = new URLSearchParams()): Session {
  const draft = {
    group: '',
    note: '',
    path: params.get('path') ?? '',
    start_line: Number(params.get(lineFields.start) ?? 1) || 0,
    end_line: params.has(lineFields.end) ? Number(params.get(lineFields.end)) || 0 : null,
    workflow_id: run ?? null,
  };
  return { draft, initial: draft, linkedRevision: params.get(sourceRevisionParam) ?? undefined };
}

export function edit(base: Annotation): Session {
  const { group, note, path, start_line, end_line, workflow_id } = base;
  const draft = { group, note, path, start_line, end_line, workflow_id };
  return { draft, initial: draft, base };
}

export function dirty({ initial, draft }: Session) {
  return (Object.keys(initial) as (keyof Draft)[]).some((key) => initial[key] !== draft[key]);
}

export function locationOf({ path, start_line, end_line }: Range) {
  const end = end_line && end_line !== start_line ? `–${end_line}` : '';
  return `${path}:${start_line}${end}`;
}

function line(n: number) {
  return Number.isSafeInteger(n) && n > 0 && n <= 0xffffffff;
}

export function rangeError({ path, start_line, end_line }: Range) {
  if (!path.trim()) return 'Enter a repository file path.';
  if (!line(start_line)) return 'Start line must be a positive whole number.';
  if (end_line !== null && (!line(end_line) || end_line < start_line))
    return 'End line must be a whole number at or after the start.';
}

export function textError({ group, note }: Draft) {
  if (!group.trim() || Array.from(group.trim()).length > 80 || /[\p{Cc}\p{Zl}\p{Zp}]/u.test(group))
    return 'Use a single-line group name of 1–80 characters without control characters.';
  if (!note.trim() || note.includes('\0') || Array.from(note.trim()).length > 4000)
    return 'Enter a note of 1–4,000 characters.';
}

export function save({ draft, base }: Session, source_revision: string) {
  const input: AnnotationInput = {
    ...draft,
    group: draft.group.trim(),
    note: draft.note.trim(),
    end_line: draft.end_line ?? draft.start_line,
    source_revision,
  };
  return base
    ? putAnnotation(base.id, { ...input, revision: base.revision })
    : createAnnotation(input);
}
