import { execFile, type ExecFileException } from 'node:child_process';
import { promisify } from 'node:util';
import { scopeHelp, type Draft, type Finding, type Note, type UnscopedNote } from './model';

const execute = promisify(execFile);

function valid(condition: unknown, what = 'response'): asserts condition {
  if (!condition) throw new Error(`Invalid Stopslop ${what}.`);
}

function record(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function json(text?: string) {
  if (!text) return;
  try {
    const value: unknown = JSON.parse(text);
    if (record(value)) return value;
  } catch {
    // Neither raw output nor JSON parse errors are safe to show with private notes.
  }
}

function positive(value: unknown): value is number {
  return typeof value === 'number' && Number.isSafeInteger(value) && value > 0;
}

function line(value: unknown): value is number {
  return positive(value) && value <= 0xffffffff;
}

function revision(value: unknown): value is string {
  return typeof value === 'string' && value.length > 0;
}

function safeComponent(part: string) {
  return part.length > 0 && !/[\\:\p{Cc}]|[. ]$/u.test(part) && part.toLowerCase() !== '.git';
}

function safePath(path: unknown, allowRoot: boolean): path is string {
  if (path === '.') return allowRoot;
  return typeof path === 'string' && path.split('/').every(safeComponent);
}

function fields(value: Record<string, unknown>) {
  const { id, source_revision, workflow_id } = value;
  if (typeof value.group !== 'string' || typeof value.note !== 'string') return false;
  if (id === undefined ? value.revision !== undefined : !positive(id) || !revision(value.revision))
    return false;
  if (source_revision !== undefined && !revision(source_revision)) return false;
  return workflow_id == null || positive(workflow_id);
}

function target(value: Record<string, unknown>) {
  const { path, scope, start_line, end_line } = value;
  if (!safePath(path, scope === 'directory')) return false;
  if (scope === 'lines') return line(start_line) && line(end_line) && end_line >= start_line;
  return (
    (scope === 'file' || scope === 'directory') &&
    start_line === undefined &&
    end_line === undefined
  );
}

function editable(value: Record<string, unknown>) {
  if (value.scope === 'unknown' || value.scope === undefined) throw new Error(scopeHelp);
  valid(fields(value) && target(value), 'annotation');
}

function note(value: unknown): Note | UnscopedNote {
  valid(
    record(value) &&
      fields(value) &&
      positive(value.id) &&
      value.workflow_id !== undefined &&
      typeof value.stale === 'boolean',
  );
  if (value.scope === undefined) {
    if (value.start_line === 1 && value.end_line === 1) {
      valid(safePath(value.path, true) && typeof value.note === 'string');
      return { scope: 'unknown', id: value.id, path: value.path, note: value.note };
    }
    value.scope = 'lines';
  }
  valid(target(value));
  return value as Note;
}

function finding(value: unknown): value is Finding {
  return (
    record(value) &&
    safePath(value.path, value.line === null) &&
    (value.line === null || line(value.line)) &&
    typeof value.firm === 'boolean' &&
    typeof value.rule === 'string' &&
    typeof value.message === 'string' &&
    (value.hint == null || typeof value.hint === 'string')
  );
}

// Process output can contain the command, note text and other private values.
function diagnostic(args: string[], error: Record<string, unknown>) {
  const fallback =
    'Stopslop failed. Check the project and the CLI configured in stopslop.executable.';
  if (args[0] !== 'annotations') return fallback;
  const { reason, details, message, kind } = error;
  switch (reason) {
    case 'stale_revision':
      return 'The note or selected source changed, read it again. Refresh notes and retry.';
    case 'stale_source':
      return 'The source changed. Review the current source and try again.';
    case 'missing_source_revision':
      return 'Refresh notes and review the current source before saving.';
  }
  const fields = record(details) && details.fields;
  const field = Array.isArray(fields) && record(fields[0]) && fields[0].field;
  switch (field) {
    case 'start_line':
    case 'end_line':
      return 'Check that the selected lines still exist in the saved file.';
    case 'path':
      return 'Check that the target exists and is included in the project.';
    case 'workflow_id':
    case '--workflow-id <WORKFLOW_ID>':
      return 'Check the workflow ID and refresh notes before retrying.';
  }
  if (kind !== undefined && kind !== 'invalid_argument') return fallback;

  // Older CLIs may omit the rejected flag. Never guess from the arguments or retry without it.
  if (!field && !reason && typeof message === 'string') {
    const rejected =
      /^(?:error: )?unexpected argument '(--scope|--workflow-id|--source-revision)'(?: found)?(?:\r?\n|$)/;
    const flag = rejected.exec(message)?.[1];
    if (flag && args.some((arg) => arg.startsWith(flag + '='))) {
      return flag === '--scope'
        ? scopeHelp
        : `Set stopslop.executable to a CLI with ${flag} support.`;
    }
  }
  return kind === 'invalid_argument'
    ? 'Stopslop rejected the arguments. Check the note and CLI version in stopslop.executable.'
    : fallback;
}

export class Stopslop {
  constructor(
    readonly root: string,
    private readonly executable: string,
  ) {}

  private async run(...args: string[]) {
    const options = {
      cwd: this.root,
      shell: false,
      windowsHide: true,
      maxBuffer: 16 * 1024 * 1024,
    };
    let result;
    try {
      const { stdout } = await execute(this.executable, ['--json', ...args], options);
      result = json(stdout);
    } catch (error) {
      const { code, stdout, stderr } = error as ExecFileException;
      result = json(stdout);
      if (code === 1 && args[0] === 'check' && result && Array.isArray(result.findings))
        return result;
      if (code === 'ENOENT' || code === 'EACCES') {
        throw new Error('Check the CLI path and permissions in stopslop.executable.');
      }
      throw new Error(diagnostic(args, json(stderr) ?? result ?? { message: stderr }));
    }
    valid(result);
    return result;
  }

  async init(): Promise<void> {
    await this.run('init');
  }

  private annotations(action: 'read' | 'save' | 'delete', ...args: string[]) {
    return this.run('annotations', action, ...args);
  }

  async list() {
    const notes: (Note | UnscopedNote)[] = [];
    let offset = 0;
    for (;;) {
      const { annotations, next } = await this.annotations('read', `--offset=${offset}`);
      valid(Array.isArray(annotations));
      for (const item of annotations) notes.push(note(item));
      if (next == null) return notes;
      valid(annotations.length > 0 && positive(next) && next > offset);
      offset = next;
    }
  }

  async directoryRevision(path: string) {
    valid(safePath(path, true), 'folder path');
    const result = await this.annotations('read', `--path=${path}`, '--scope=directory');
    valid(
      result.path === path &&
        result.scope === 'directory' &&
        target(result) &&
        revision(result.source_revision),
      'folder preview',
    );
    return result.source_revision;
  }

  async save(input: Draft) {
    editable(input);
    const args = [`--path=${input.path}`, `--group=${input.group}`, `--note=${input.note}`];
    if (input.scope === 'lines') {
      args.push(`--start-line=${input.start_line}`, `--end-line=${input.end_line}`);
    } else {
      args.push(`--scope=${input.scope}`);
    }
    if (input.id !== undefined) args.push(`--id=${input.id}`, `--revision=${input.revision}`);
    if (input.source_revision !== undefined)
      args.push(`--source-revision=${input.source_revision}`);
    if (input.workflow_id != null) args.push(`--workflow-id=${input.workflow_id}`);
    const saved = note(await this.annotations('save', ...args));
    valid(saved.path === input.path);
    if (saved.scope === 'unknown') {
      valid(input.scope === 'lines' && input.start_line === 1 && input.end_line === 1);
    } else if (input.scope === 'lines') {
      valid(
        saved.scope === 'lines' &&
          saved.start_line === input.start_line &&
          saved.end_line === input.end_line,
      );
    } else {
      valid(saved.scope === input.scope);
    }
    valid(input.id === undefined || saved.id === input.id);
    return saved;
  }

  async delete(item: Note): Promise<void> {
    editable(item);
    valid(positive(item.id), 'annotation');
    const result = await this.annotations('delete', String(item.id), `--revision=${item.revision}`);
    valid(result.id === item.id);
  }

  async check(): Promise<{ findings: Finding[]; unasked: string[] }> {
    const { findings, unasked } = await this.run('check', '--no-run');
    valid(
      Array.isArray(findings) &&
        findings.every(finding) &&
        Array.isArray(unasked) &&
        unasked.every((rule) => typeof rule === 'string'),
    );
    return { findings, unasked };
  }
}
