import * as vs from 'vscode';

import {
  handoff,
  lines,
  location,
  notesForEditor,
  noteText,
  preview,
  scopeHelp,
  titlePrefix,
  type Entry,
  type Note,
} from './model';
import { noteUri } from './notes';
import { compose, messageError, presets } from './picker';
import { errorMessage, relativePath, type Project } from './project';
import { capture, checkSaved, findDocument, revision, type Mode } from './target';

export type Shortcut = { message?: string; preset?: number };

function shortcut(uri: vs.Uri, args: Shortcut) {
  if (args.preset === undefined) return args.message;
  const message = presets(uri)[args.preset - 1];
  if (!message) throw new Error('Choose a preset number from stopslop.presets, starting at 1.');
  return message;
}

async function recover(error: unknown, text: string) {
  const copy = 'Copy Note';
  if ((await vs.window.showErrorMessage(errorMessage(error), copy)) === copy) {
    await vs.env.clipboard.writeText(text);
  }
}

export async function addNote(project: Project, uri: vs.Uri, mode: Mode, args: Shortcut) {
  const anchor = await capture(project, uri, mode);
  if (!anchor) return;
  const message = shortcut(uri, args) ?? (await compose(uri, anchor));
  if (message === undefined) return;
  try {
    const note = noteText(message);
    if (!(await project.initialize())) return;
    let source_revision = anchor.source_revision;
    if (anchor.target.scope === 'directory' && source_revision === undefined) {
      source_revision = await project.cli.directoryRevision(anchor.target.path);
      const save = 'Save Note';
      const answer = await vs.window.showWarningMessage(
        'Save this note on the current contents of ' + uri.fsPath + '?',
        { modal: true, detail: 'The folder was first checked after setup.\n\n' + note },
        save,
      );
      if (answer !== save) return;
    }
    checkSaved(project.root, anchor.target, anchor.editor?.document, anchor.version);
    return await project.cli.save({
      ...anchor.target,
      source_revision,
      group: 'review',
      note,
    });
  } catch (error) {
    await recover(error, message);
  }
}

export async function openNote(entry: Entry) {
  if (entry.note.scope === 'directory') {
    await vs.commands.executeCommand('revealInExplorer', noteUri(entry));
    return;
  }
  await showSource(entry);
}

async function showSource(entry: Entry) {
  const { note } = entry;
  const doc = await vs.workspace.openTextDocument(noteUri(entry));
  const editor = await vs.window.showTextDocument(doc);
  if (note.scope === 'lines') {
    const start = doc.lineAt(Math.min(note.start_line, doc.lineCount) - 1).range.start;
    const end = doc.lineAt(Math.min(note.end_line, doc.lineCount) - 1).range.end;
    editor.selection = new vs.Selection(start, end);
    editor.revealRange(editor.selection, vs.TextEditorRevealType.InCenterIfOutsideViewport);
  }
  return doc;
}

export async function editNote(project: Project, entry: Entry) {
  const { note, root } = entry;
  let source_revision = note.source_revision;
  let doc: vs.TextDocument | undefined;
  let version: number | undefined;
  if (note.stale) {
    if (note.scope !== 'lines' && !source_revision) {
      throw new Error('The target is missing or unreadable. Restore it or delete the note.');
    }
    if (note.scope === 'lines') doc = await showSource(entry);
    if (note.scope === 'file') doc = findDocument(noteUri(entry));
    version = doc?.version;
    checkSaved(root, note, doc, version);
    if (doc) {
      const current = await revision(root, noteUri(entry), doc);
      if (note.scope === 'file' && current !== source_revision) {
        throw new Error('The file changed. Refresh notes and review the current file.');
      }
      source_revision = current;
    }
    const confirm = 'Use Current Source';
    const answer = await vs.window.showWarningMessage(
      'Keep this note on the current version of ' + location(note) + '?',
      { modal: true, detail: note.note },
      confirm,
    );
    if (answer !== confirm) return;
  }
  const text = await vs.window.showInputBox({
    title: 'Edit note · ' + location(note),
    value: note.note,
    validateInput: messageError,
    prompt: 'Enter to save. Escape to cancel.',
  });
  if (text === undefined || (text === note.note && !note.stale)) return;
  try {
    if (note.stale) checkSaved(root, note, doc, version);
    return await project.cli.save({ ...note, source_revision, note: noteText(text) });
  } catch (error) {
    await recover(error, text);
  }
}

export async function chooseNote(project: Project, editor: vs.TextEditor) {
  const path = relativePath(project.root, editor.document.uri.fsPath);
  const { start, end } = editor.selection;
  const selection = lines(path, start, end);
  const entries = notesForEditor(project.entries, path, selection.start_line, selection.end_line);
  if (!entries.length) {
    if (project.unscoped.length) {
      vs.window.setStatusBarMessage(titlePrefix + 'No editable notes here. ' + scopeHelp, 6000);
      return;
    }
    vs.window.setStatusBarMessage(titlePrefix + 'No notes for this file', 3000);
    return;
  }
  if (entries.length === 1) return entries[0];
  const items = entries.map((entry) => ({
    label: preview(entry.note.note),
    description: location(entry.note),
    detail: `#${entry.note.id} · ${entry.note.group}${entry.note.stale ? ' · Source changed' : ''}`,
    entry,
  }));
  const choice = await vs.window.showQuickPick(items, {
    title: 'Delete a Stopslop note',
    placeHolder: 'Choose a note by text or location',
    matchOnDescription: true,
    matchOnDetail: true,
  });
  return choice?.entry;
}

export async function removeNote(project: Project, { note }: Entry) {
  const button = 'Delete Note';
  const choice = await vs.window.showWarningMessage(
    'Delete note on ' + location(note) + '?',
    { modal: true, detail: preview(note.note, 220) },
    button,
  );
  if (choice !== button) return false;
  await project.cli.delete(note);
  return true;
}

export async function copyNotes(notes: Note[], readOnly = 0) {
  if (!notes.length && readOnly) throw new Error('All notes are read-only. ' + scopeHelp);
  if (!notes.length) throw new Error('There are no notes to copy.');
  await vs.env.clipboard.writeText(handoff(notes));
  const skipped = readOnly ? ' · ' + readOnly + ' read-only skipped' : '';
  vs.window.setStatusBarMessage(
    '$(check) Copied ' +
      notes.length +
      (notes.length === 1 ? ' note' : ' notes') +
      ' for your agent' +
      skipped,
    3200,
  );
}
