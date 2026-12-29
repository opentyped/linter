import { createHash } from 'node:crypto';
import { readFile, realpath, stat } from 'node:fs/promises';
import { dirname } from 'node:path';
import * as vs from 'vscode';

import { covers, lines, location, type Target } from './model';
import { relativePath, within } from './project';

export type Mode = 'auto' | 'function' | 'file' | 'directory' | 'line';

export type Anchor = {
  target: Target;
  title: string;
  source_revision?: string;
  editor?: vs.TextEditor;
  version?: number;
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

async function currentFunction(editor: vs.TextEditor, explicit: boolean) {
  const cursor = editor.selection.active;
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
  return enclosing(result ?? [], cursor);
}

async function rangeTarget(editor: vs.TextEditor, path: string, mode: Mode) {
  const { selection } = editor;
  if (!selection.isEmpty && mode === 'auto') {
    return { target: lines(path, selection.start, selection.end), label: 'Selection' };
  }
  if (mode === 'auto' || mode === 'function') {
    const symbol = await currentFunction(editor, mode === 'function');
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
  if ((await stat(path)).size > 16 * 1024 * 1024) throw new Error('Choose a file up to 16 MiB.');
  const bytes = await readFile(path);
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

export function checkSaved(root: string, target: Target) {
  for (const doc of vs.workspace.textDocuments) {
    if (!doc.isDirty || doc.uri.scheme !== 'file' || !within(root, doc.uri.fsPath)) continue;
    if (covers(target, relativePath(root, doc.uri.fsPath))) {
      throw new Error('Save ' + relativePath(root, doc.uri.fsPath) + ' before annotating it.');
    }
  }
}

export async function capture(root: string, uri: vs.Uri, mode: Mode): Promise<Anchor> {
  const path = relativePath(root, uri.fsPath);
  if (mode === 'directory') {
    const target: Target = { path, scope: mode };
    checkSaved(root, target);
    return { target, title: 'Folder · ' + location(target) };
  }
  const editor = vs.window.visibleTextEditors.find(
    (item) => item.document.uri.toString() === uri.toString(),
  );
  const doc =
    editor?.document ??
    vs.workspace.textDocuments.find((item) => item.uri.toString() === uri.toString());
  checkSaved(root, { scope: 'file', path });
  const version = doc?.version;
  const source_revision = await revision(root, uri, doc);
  if (!editor || mode === 'file' || (!doc?.getText() && mode === 'auto')) {
    return { target: { scope: 'file', path }, title: 'File · ' + path, source_revision };
  }
  const { target, label } = await rangeTarget(editor, path, mode);
  return { target, title: label + ' · ' + location(target), source_revision, editor, version };
}

export function currentUri(mode: Mode, resource?: vs.Uri) {
  if (resource) return resource;
  const editor = vs.window.activeTextEditor;
  if (!editor) throw new Error('Open a file or choose a file or folder in Explorer.');
  return mode === 'directory'
    ? vs.Uri.file(dirname(editor.document.uri.fsPath))
    : editor.document.uri;
}
