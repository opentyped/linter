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
import { capture, checkSaved, revision, type Mode } from './target';

export type Shortcut = { message?: string; preset?: number };

function shortcut(uri: vs.Uri, args: Shortcut) {
  if (args.preset === undefined) return args.message;
  const message = presets(uri)[args.preset - 1];
  if (!message) throw new Error('Choose a preset number from stopslop.presets, starting at 1.');
  return message;
}

async function saveBuffer(uri: vs.Uri) {
  const doc = vs.workspace.textDocuments.find((item) => item.uri.toString() === uri.toString());
  if (!doc?.isDirty) return true;
  const save = 'Save and Continue';
  const reply = await vs.window.showInformationMessage(
    'Save this file before adding a note?',
    save,
  );
  return reply === save && (await doc.save());
}

async function recover(error: unknown, text: string) {
  const copy = 'Copy Note';
  if ((await vs.window.showErrorMessage(errorMessage(error), copy)) === copy) {
    await vs.env.clipboard.writeText(text);
  }
}

export async function addNote(project: Project, uri: vs.Uri, mode: Mode, args: Shortcut) {
  if (!(await saveBuffer(uri))) return;
  const anchor = await capture(project.root, uri, mode);
  const message = shortcut(uri, args) ?? (await compose(uri, anchor));
  if (message === undefined) return;
  try {
    const note = noteText(message);
    if (!(await project.initialize())) return;
    if (anchor.editor && anchor.editor.document.version !== anchor.version) {
      throw new Error('The editor changed while you wrote this note.');
    }
    checkSaved(project.root, anchor.target);
    return await project.cli.save({
      ...anchor.target,
      source_revision: anchor.source_revision,
      group: 'review',
      note,
    });
  } catch (error) {
    await recover(error, message);
  }
}

export async function openNote(entry: Entry) {
  const { note } = entry;
  const uri = noteUri(entry);
  if (note.scope === 'directory') {
    await vs.commands.executeCommand('revealInExplorer', uri);
    return;
  }
  const doc = await vs.workspace.openTextDocument(uri);
  const editor = await vs.window.showTextDocument(doc);
  if (note.scope === 'lines') {
    const start = doc.lineAt(Math.min(note.start_line, doc.lineCount) - 1).range.start;
    const end = doc.lineAt(Math.min(note.end_line, doc.lineCount) - 1).range.end;
    editor.selection = new vs.Selection(start, end);
    editor.revealRange(editor.selection, vs.TextEditorRevealType.InCenterIfOutsideViewport);
  }
}

async function reviewed(entry: Entry) {
  const { note, root } = entry;
  if (!note.stale) return { ...note };
  checkSaved(root, note);
  const confirm = 'Use Current Source';
  if (note.scope !== 'lines' && !note.source_revision) {
    throw new Error('The target is missing or unreadable. Restore it or delete the note.');
  }
  const source =
    note.scope === 'lines' ? await revision(root, noteUri(entry)) : note.source_revision;
  const answer = await vs.window.showWarningMessage(
    'Keep this note on the current version of ' + location(note) + '?',
    { modal: true, detail: note.note },
    confirm,
  );
  if (answer === confirm) return { ...note, source_revision: source };
}

export async function editNote(project: Project, entry: Entry) {
  const { note } = entry;
  if (note.stale && note.scope === 'lines') await openNote(entry);
  const draft = await reviewed(entry);
  if (!draft) return;
  const text = await vs.window.showInputBox({
    title: 'Edit note · ' + location(note),
    value: note.note,
    validateInput: messageError,
    prompt: 'Enter to save. Escape to cancel.',
  });
  if (text === undefined || (text === note.note && !note.stale)) return;
  try {
    return await project.cli.save({ ...draft, note: noteText(text) });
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
