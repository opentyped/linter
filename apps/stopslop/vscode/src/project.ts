import { existsSync } from 'node:fs';
import { homedir } from 'node:os';
import { basename, delimiter, dirname, isAbsolute, join, relative, sep } from 'node:path';
import * as vs from 'vscode';

import { Stopslop } from './cli';
import type { Entry, UnscopedNote } from './model';

const databasePath = join('stopslop', 'stopslop.db');
const projectMarkers = ['.git', databasePath, join('stopslop', 'stopslop.spec')];

export function setting<T>(uri: vs.Uri, key: string): T {
  return vs.workspace.getConfiguration('stopslop', uri).get<T>(key)!;
}

function executable(root: string) {
  const configured = setting<string>(vs.Uri.file(root), 'executable')?.trim();
  if (configured) {
    if (!isAbsolute(configured)) throw new Error('Use an absolute path for stopslop.executable.');
    return configured;
  }
  const paths = [
    ...(process.env.PATH ?? '').split(delimiter),
    join(homedir(), '.nix-profile', 'bin'),
    join(homedir(), '.local', 'bin'),
    '/opt/homebrew/bin',
    '/usr/local/bin',
  ];
  for (const dir of paths) {
    if (!isAbsolute(dir) || within(root, dir)) continue;
    const bin = join(dir, process.platform === 'win32' ? 'stopslop.exe' : 'stopslop');
    if (existsSync(bin)) return bin;
  }
  throw new Error('Install Stopslop or set the absolute CLI path in stopslop.executable.');
}

export function within(root: string, file: string) {
  const path = relative(root, file);
  return path !== '..' && !path.startsWith('..' + sep) && !isAbsolute(path);
}

export function relativePath(root: string, file: string) {
  if (!within(root, file)) throw new Error('Choose a target inside the project.');
  return relative(root, file).split(sep).join('/') || '.';
}

// Stopslop resolves paths from the closest project, even in a subfolder workspace.
export function projectRoot(folder: string) {
  for (let here = folder; ; here = dirname(here)) {
    if (projectMarkers.some((path) => existsSync(join(here, path)))) return here;
    if (dirname(here) === here) return folder;
  }
}

export function localFolders() {
  const folders = (vs.workspace.workspaceFolders ?? []).filter(({ uri }) => uri.scheme === 'file');
  return Array.from(new Set(folders.map(({ uri }) => projectRoot(uri.fsPath))));
}

export function errorMessage(error: unknown) {
  return error instanceof Error ? error.message : String(error);
}

export class Project {
  readonly uri: vs.Uri;
  entries: Entry[] = [];
  unscoped: UnscopedNote[] = [];
  error?: string;
  private refreshId = 0;

  constructor(readonly root: string) {
    this.uri = vs.Uri.file(root);
  }

  get cli() {
    if (!vs.workspace.isTrusted) throw new Error('Stopslop requires a trusted workspace.');
    return new Stopslop(this.root, executable(this.root));
  }

  get initialized() {
    return existsSync(join(this.root, databasePath));
  }

  async initialize() {
    if (this.initialized) return true;
    const button = 'Initialize Stopslop';
    const action = await vs.window.showInformationMessage(
      'Create the Stopslop database in ' + basename(this.root) + ' and ignore it in Git?',
      { modal: true, detail: this.root },
      button,
    );
    if (action !== button) return false;
    await this.cli.init();
    return true;
  }

  async refresh() {
    const id = ++this.refreshId;
    try {
      const notes = this.initialized ? await this.cli.list() : [];
      if (id !== this.refreshId) return;
      this.error = undefined;
      this.entries = [];
      this.unscoped = [];
      for (const note of notes) {
        if (note.scope === 'unknown') this.unscoped.push(note);
        else this.entries.push({ root: this.root, note });
      }
    } catch (error) {
      if (id !== this.refreshId) return;
      this.error = errorMessage(error);
      this.entries = [];
      this.unscoped = [];
    }
  }
}

export function projectAt(projects: Project[], uri: vs.Uri) {
  if (uri.scheme !== 'file' || !vs.workspace.getWorkspaceFolder(uri)) return;
  return projects
    .filter((p) => within(p.root, uri.fsPath))
    .sort((a, b) => b.root.length - a.root.length)[0];
}
