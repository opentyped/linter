import { basename, dirname, join } from 'node:path';
import * as vs from 'vscode';

import { location, preview, scopeHelp, type Entry, type Note, type UnscopedNote } from './model';
import type { Project } from './project';

type Group = { resource: vs.Uri; entries: Entry[] };
type Row = Group | Entry | { error: string } | { root: string; unscoped: UnscopedNote };

export const staleColor = new vs.ThemeColor('editorWarning.foreground');

export function noteUri({ root, note }: Entry) {
  return vs.Uri.file(join(root, note.path));
}

function caption(note: Note) {
  const review = note.stale ? 'Source changed · ' : '';
  return review + location(note) + ' · ' + note.group;
}

export function asMarkdown(entry: Entry, actions = false) {
  const { note } = entry;
  const content = new vs.MarkdownString();
  content.appendMarkdown('**').appendText(caption(note)).appendMarkdown('**\n\n');
  content.appendText(note.note);
  if (actions) {
    const ref = { root: entry.root, id: note.id, revision: note.revision };
    const args = encodeURIComponent(JSON.stringify([ref]));
    const links = {
      'stopslop.edit': note.stale ? 'Review' : 'Edit',
      'stopslop.copyFeedback': 'Copy for agent',
      'stopslop.remove': 'Delete',
    };
    content.isTrusted = { enabledCommands: Object.keys(links) };
    const actions = Object.entries(links).map(
      ([command, title]) => `[${title}](command:${command}?${args})`,
    );
    content.appendMarkdown('\n\n' + actions.join(' · '));
  }
  return content;
}

function leaf(entry: Entry) {
  const note = entry.note;
  const row = new vs.TreeItem(preview(note.note));
  row.id = JSON.stringify([entry.root, note.id]);
  row.contextValue = 'review';
  row.description = caption(note);
  row.iconPath = note.stale ? new vs.ThemeIcon('history', staleColor) : new vs.ThemeIcon('comment');
  row.tooltip = asMarkdown(entry);
  row.command = { command: 'stopslop.openNote', title: 'Open Note', arguments: [entry] };
  return row;
}

function readOnly(root: string, note: UnscopedNote) {
  const row = new vs.TreeItem(preview(note.note));
  row.id = JSON.stringify([root, note.id]);
  row.description = 'Read-only · ' + note.path;
  row.iconPath = new vs.ThemeIcon('lock');
  row.tooltip = new vs.MarkdownString()
    .appendText('This CLI cannot distinguish line 1 from a file or folder. ' + scopeHelp)
    .appendMarkdown('\n\n')
    .appendText(note.note);
  return row;
}

export class Notebook implements vs.TreeDataProvider<Row>, vs.FileDecorationProvider {
  private readonly changes = new vs.EventEmitter<void>();
  private readonly badges = new vs.EventEmitter<undefined>();
  private readonly paths = new Map<string, Group>();
  private rows: Row[] = [];
  readonly onDidChangeTreeData = this.changes.event;
  readonly onDidChangeFileDecorations = this.badges.event;

  update(projects: Project[]) {
    this.paths.clear();
    this.rows = [];
    for (const project of projects) {
      if (project.error) this.rows.push({ error: basename(project.root) + ' · ' + project.error });
      for (const unscoped of project.unscoped) this.rows.push({ root: project.root, unscoped });
      for (const entry of project.entries) {
        const resource = noteUri(entry);
        const key = resource.toString();
        let group = this.paths.get(key);
        if (!group) {
          group = { resource, entries: [] };
          this.paths.set(key, group);
          this.rows.push(group);
        }
        group.entries.push(entry);
      }
    }
    this.changes.fire();
    this.badges.fire(undefined);
  }

  getChildren(row?: Row) {
    if (!row) return this.rows;
    return 'entries' in row ? row.entries : [];
  }

  getTreeItem(row: Row): vs.TreeItem {
    if ('note' in row) return leaf(row);
    if ('unscoped' in row) return readOnly(row.root, row.unscoped);
    if ('error' in row) {
      const problem = new vs.TreeItem(row.error);
      problem.tooltip = row.error;
      problem.iconPath = new vs.ThemeIcon('warning');
      return problem;
    }
    const first = row.entries[0]!;
    const title = basename(row.resource.fsPath);
    const folder = first.note.scope === 'directory';
    const item = new vs.TreeItem(title, vs.TreeItemCollapsibleState.Expanded);
    item.id = row.resource.toString();
    item.resourceUri = row.resource;
    item.iconPath = folder ? vs.ThemeIcon.Folder : vs.ThemeIcon.File;
    const project = (vs.workspace.workspaceFolders?.length ?? 0) > 1 ? basename(first.root) : '';
    const parent = dirname(first.note.path);
    item.description = [project, parent === '.' ? '' : parent].filter(Boolean).join(' / ');
    item.tooltip = row.resource.fsPath;
    return item;
  }

  provideFileDecoration(uri: vs.Uri) {
    const group = this.paths.get(uri.toString());
    if (!group) return;
    const stale = group.entries.some(({ note }) => note.stale);
    const tip = group.entries
      .map(({ note }) => caption(note) + ' — ' + preview(note.note))
      .join('\n');
    return new vs.FileDecoration(
      stale ? '!' : '✎',
      tip,
      stale ? new vs.ThemeColor('list.warningForeground') : undefined,
    );
  }

  dispose() {
    this.badges.dispose();
    this.changes.dispose();
  }
}
