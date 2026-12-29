import { createHash } from 'node:crypto';
import { createReadStream } from 'node:fs';
import { realpath } from 'node:fs/promises';
import { dirname } from 'node:path';
import * as vs from 'vscode';

import { covers, lines, location, type Target } from './model';
import { relativePath, within, type Project } from './project';

export type Mode = 'auto' | 'function' | 'file' | 'directory' | 'line';

export type Anchor = {
  target: Target;
  title: string;
  source_revision?: string;
  editor?: vs.TextEditor;
  version?: number;
};

type EditorSnapshot = {
  editor: vs.TextEditor;
  selection: vs.Selection;
  version: number;
};

type Symbol = vs.DocumentSymbol | vs.SymbolInformation;

function* symbols(items: Symbol[]): Generator<Symbol> {
  for (const item of items) {
    yield item;
    if ('children' in item) yield* symbols(item.children);
  }
}

function enclosing(items: Symbol[], cursor: vs.Position) {
  const functions = [vs.SymbolKind.Method, vs.SymbolKind.Function, vs.SymbolKind.Constructor];
  let nearest: { name: string; range: vs.Range } | undefined;
  for (const item of symbols(items)) {
    if (!functions.includes(item.kind)) continue;
    const range = 'range' in item ? item.range : item.location.range;
    if (range.contains(cursor) && (!nearest || nearest.range.contains(range))) {
      nearest = { name: item.name, range };
    }
  }
  return nearest;
}

async function currentFunction(snapshot: EditorSnapshot, explicit: boolean) {
  const { editor, selection } = snapshot;
  const results = Promise.resolve(
    vs.commands.executeCommand<Symbol[]>(
      'vscode.executeDocumentSymbolProvider',
      editor.document.uri,
    ),
  ).catch(() => []);
  // A language server starting up must not hold the quick note command open.
  let timer: NodeJS.Timeout | undefined;
  const deadline = new Promise<Symbol[]>((resolve) => {
    timer = setTimeout(() => resolve([]), explicit ? 3000 : 220);
  });
  const result = await Promise.race([results, deadline]);
  clearTimeout(timer);
  return enclosing(result ?? [], selection.active);
}

async function rangeTarget(snapshot: EditorSnapshot, path: string, mode: Mode) {
  const { selection } = snapshot;
  if (!selection.isEmpty && mode === 'auto') {
    return { target: lines(path, selection.start, selection.end), label: 'Selection' };
  }
  if (mode === 'auto' || mode === 'function') {
    const symbol = await currentFunction(snapshot, mode === 'function');
    if (symbol) {
      return { target: lines(path, symbol.range.start, symbol.range.end), label: symbol.name };
    }
    if (mode === 'function') {
      throw new Error('No function found here. Select its lines and choose Add Note.');
    }
  }
  return { target: lines(path, selection.active, selection.active), label: 'Line' };
}

export async function revision(root: string, uri: vs.Uri, doc?: vs.TextDocument) {
  const path = await realpath(uri.fsPath);
  if (!within(await realpath(root), path)) throw new Error('Choose a file inside this project.');
  const limit = 16 * 1024 * 1024;
  const chunks: Buffer[] = [];
  // The inclusive end reads one extra byte to detect overflow even if the file grows.
  for await (const chunk of createReadStream(path, { end: limit })) chunks.push(chunk);
  const bytes = Buffer.concat(chunks);
  if (bytes.length > limit) throw new Error('Choose a file up to 16 MiB.');
  if (doc) {
    const text = new TextDecoder('utf-8', { fatal: true }).decode(bytes);
    if (doc.isDirty || text.replace(/\r\n/g, '\n') !== doc.getText().replace(/\r\n/g, '\n')) {
      throw new Error(
        'The saved file differs from the editor. Save or reload it before annotating.',
      );
    }
  }
  return createHash('sha256').update(bytes).digest('hex');
}

export function findDocument(uri: vs.Uri) {
  return vs.workspace.textDocuments.find((item) => item.uri.toString() === uri.toString());
}

export function checkSaved(
  root: string,
  target: Target,
  reviewed?: vs.TextDocument,
  version?: number,
) {
  if (reviewed && (reviewed.isClosed || reviewed.isDirty || reviewed.version !== version)) {
    throw new Error('The editor changed. Save or reload the file and try again.');
  }
  for (const doc of vs.workspace.textDocuments) {
    if (!doc.isDirty || doc.uri.scheme !== 'file' || !within(root, doc.uri.fsPath)) continue;
    if (covers(target, relativePath(root, doc.uri.fsPath))) {
      throw new Error('Save ' + relativePath(root, doc.uri.fsPath) + ' before annotating it.');
    }
  }
}

function editorSnapshot(uri: vs.Uri, mode: Mode): EditorSnapshot | undefined {
  if (mode === 'file') return;
  const matches = vs.window.visibleTextEditors.filter(
    (item) => item.document.uri.toString() === uri.toString(),
  );
  if (!matches.length && mode === 'auto') return;
  const editor =
    matches.length === 1 ? matches[0] : matches.find((item) => item === vs.window.activeTextEditor);
  if (!editor) throw new Error('Focus the editor where you want to add the note.');
  return { editor, selection: editor.selection, version: editor.document.version };
}

async function saveBuffer(doc?: vs.TextDocument) {
  if (!doc?.isDirty) return true;
  const save = 'Save and Continue';
  const reply = await vs.window.showInformationMessage(
    'Save this file before adding a note?',
    save,
  );
  return reply === save && (await doc.save());
}

export async function capture(
  project: Project,
  uri: vs.Uri,
  mode: Mode,
): Promise<Anchor | undefined> {
  const { root } = project;
  const path = relativePath(root, uri.fsPath);
  if (mode === 'directory') {
    const target: Target = { path, scope: mode };
    checkSaved(root, target);
    const source_revision = project.initialized
      ? await project.cli.directoryRevision(path)
      : undefined;
    return { target, title: 'Folder · ' + location(target), source_revision };
  }
  const snapshot = editorSnapshot(uri, mode);
  const doc = snapshot?.editor.document ?? findDocument(uri);
  if (!(await saveBuffer(doc))) return;
  checkSaved(root, { scope: 'file', path });
  const source = { ...snapshot, source_revision: await revision(root, uri, doc) };
  if (!snapshot || (mode === 'auto' && !doc?.getText())) {
    return { target: { scope: 'file', path }, title: 'File · ' + path, ...source };
  }
  const { target, label } = await rangeTarget(snapshot, path, mode);
  return { target, title: label + ' · ' + location(target), ...source };
}

export function currentUri(mode: Mode, resource?: vs.Uri) {
  if (resource) return resource;
  const editor = vs.window.activeTextEditor;
  if (!editor) throw new Error('Open a file or choose a file or folder in Explorer.');
  return mode === 'directory'
    ? vs.Uri.file(dirname(editor.document.uri.fsPath))
    : editor.document.uri;
}
