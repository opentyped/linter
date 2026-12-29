import * as vs from 'vscode';

import { covers, preview, type Entry } from './model';
import { asMarkdown, staleColor } from './notes';
import { projectAt, relativePath, type Project } from './project';

function marker(color: vs.ThemeColor) {
  return vs.window.createTextEditorDecorationType({
    isWholeLine: true,
    rangeBehavior: vs.DecorationRangeBehavior.ClosedClosed,
    overviewRulerColor: color,
    overviewRulerLane: vs.OverviewRulerLane.Right,
    after: { color, margin: '0 0 0 1.5em', fontStyle: 'italic' },
  });
}

function label({ note }: Entry, count: number) {
  const scope =
    note.scope === 'directory' ? note.path + '/ · ' : note.scope === 'file' ? 'File · ' : '';
  const badge = count > 1 ? count + ' notes · ' : '';
  return (note.stale ? '↻ Review · ' : '✎ ') + badge + scope + preview(note.note, 56);
}

function atLine(entries: Entry[], path: string, last: number) {
  const rows = new Map<number, Entry[]>();
  for (const entry of entries) {
    const note = entry.note;
    if (!covers(note, path)) continue;
    const line = note.scope === 'lines' ? Math.min(last, note.start_line - 1) : 0;
    const row = rows.get(line) ?? [];
    row.push(entry);
    rows.set(line, row);
  }
  return rows;
}

export class InlineNotes {
  private readonly current = marker(new vs.ThemeColor('editorCodeLens.foreground'));
  private readonly stale = marker(staleColor);

  show(editor: vs.TextEditor, projects: Project[]) {
    const { document } = editor;
    const project = projectAt(projects, document.uri);
    const active: vs.DecorationOptions[] = [];
    const stale: vs.DecorationOptions[] = [];
    if (project && !document.isDirty) {
      const path = relativePath(project.root, document.uri.fsPath);
      for (const [line, entries] of atLine(project.entries, path, document.lineCount - 1)) {
        const changed = entries.find((entry) => entry.note.stale);
        const entry = changed ?? entries.at(-1)!;
        const options = changed ? stale : active;
        options.push({
          range: document.lineAt(line).range,
          hoverMessage: entries.map((item) => asMarkdown(item, true)),
          renderOptions: { after: { contentText: label(entry, entries.length) } },
        });
      }
    }
    editor.setDecorations(this.current, active);
    editor.setDecorations(this.stale, stale);
  }

  dispose() {
    this.current.dispose();
    this.stale.dispose();
  }
}
