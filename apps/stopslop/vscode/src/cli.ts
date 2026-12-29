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

function revision(value: unknown) {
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
      const message = json(stderr)?.message ?? result?.message;
      // Older versions omit the unknown flag's name in JSON diagnostics.
      const detail = typeof message === 'string' ? message : (stderr ?? '');
      if (
        args.some((arg) => arg.startsWith('--scope=')) &&
        /unexpected argument|--scope/i.test(detail)
      ) {
        throw new Error('This CLI only supports line notes. ' + scopeHelp);
      }
      // execFile errors include the entire command, including --note.
      const body = args.find((arg) => arg.startsWith('--note='))?.slice(7);
      if (typeof message === 'string' && message) {
        throw new Error(body ? message.replaceAll(body, '[redacted]') : message);
      }
      throw new Error(`Stopslop failed (${code ?? 'no exit code'}).`);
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
