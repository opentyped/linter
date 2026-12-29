export type Target =
  | { path: string; scope: 'lines'; start_line: number; end_line: number }
  | { path: string; scope: 'file' }
  | { path: string; scope: 'directory' };

export type Note = Target & {
  id: number;
  group: string;
  note: string;
  stale: boolean;
  revision: string;
  source_revision?: string;
  workflow_id: number | null;
};

// A line-only CLI can report the same anchor for line 1, a file or a directory.
// Keep only what the Notes view can show without guessing a target.
export type UnscopedNote = Pick<Note, 'id' | 'path' | 'note'> & { scope: 'unknown' };

export const scopeHelp = 'Set stopslop.executable to a CLI with --scope support.';

export type Draft = Target & {
  group: string;
  note: string;
  source_revision?: string;
  id?: number;
  revision?: string;
  workflow_id?: number | null;
};

export type Finding = {
  path: string;
  line: number | null;
  message: string;
  rule: string;
  hint?: string | null;
  firm: boolean;
};

export type Entry = { root: string; note: Note };
export type Reference = Entry | { root: string; id: number; revision: string };

export const titlePrefix = 'Stopslop · ';

export function lines(
  path: string,
  start: { line: number },
  end: { line: number; character: number },
): Extract<Target, { scope: 'lines' }> {
  // VS Code orders a selection even when the user selected backwards. Its end is exclusive.
  const last = end.line > start.line && end.character === 0 ? end.line : end.line + 1;
  return { path, scope: 'lines', start_line: start.line + 1, end_line: last };
}

export function location(target: Target): string {
  if (target.scope === 'directory') return target.path + '/';
  if (target.scope === 'file') return target.path;
  const { start_line: first, end_line: last } = target;
  return target.path + ':' + first + (first === last ? '' : '-' + last);
}

export function covers(target: Target, path: string): boolean {
  if (target.scope === 'directory')
    return target.path === '.' || path.startsWith(target.path + '/');
  return path === target.path;
}

// Keep stale notes reachable even when their original lines no longer exist.
export function notesForEditor(entries: Entry[], path: string, first: number, last: number) {
  const priority = ({ note }: Entry) => {
    if (note.scope === 'directory') return 3;
    if (note.scope === 'file') return 2;
    return note.start_line <= last && note.end_line >= first ? 0 : 1;
  };
  return entries.filter(({ note }) => covers(note, path)).sort((a, b) => priority(a) - priority(b));
}

export function noteText(message: string): string {
  const clean = message.trim();
  if (!clean || clean.includes('\0') || Array.from(clean).length > 4000) {
    throw new Error('Write a note between 1 and 4,000 characters.');
  }
  return clean;
}

export function preview(text: string, limit = 85): string {
  const single = text.replace(/\s+/gu, ' ').trim();
  const chars = Array.from(single);
  return chars.length <= limit ? single : chars.slice(0, limit - 1).join('') + '…';
}

export function handoff(notes: Note[]): string {
  const rows = notes.map((note) => {
    const status = note.stale ? ' (source changed, verify first)' : '';
    const run = note.workflow_id ? ' · workflow ' + note.workflow_id : '';
    const text = note.note.replace(/\r?\n/g, '\n  ');
    return (
      '- #' + note.id + ' ' + location(note) + ' [' + note.group + run + ']' + status + ' — ' + text
    );
  });
  return [
    'Review these notes as questions about requirements. Ask what must survive before removing anything.',
    'Start with blind design and concepts. Keep the notes, paths and prior designs out of the brief.',
    'After the outline review, verify each current target and revision. Check every change.',
    '',
    ...rows,
  ].join('\n');
}
