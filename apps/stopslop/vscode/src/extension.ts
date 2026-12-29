import { stat } from 'node:fs/promises';
import { dirname } from 'node:path';
import * as vs from 'vscode';

import { Checks } from './check';
import { InlineNotes } from './inline';
import { scopeHelp, titlePrefix, type Reference } from './model';
import { Notebook } from './notes';
import { Project, errorMessage, localFolders, projectAt, setting } from './project';
import {
  addNote,
  chooseNote,
  copyNotes,
  editNote,
  openNote,
  removeNote,
  type Shortcut,
} from './review';
import { currentUri, type Mode } from './target';

class Session {
  projects: Project[] = [];
  readonly tree = new Notebook();
  readonly checks = new Checks();
  readonly inline = new InlineNotes();
  private listeners: vs.Disposable[] = [];

  async connect() {
    this.listeners.splice(0).forEach((item) => item.dispose());
    this.checks.reset();
    this.projects = localFolders().map((root) => new Project(root));
    this.listeners = this.projects.map((project) => watch(this, project));
    await this.refresh();
  }

  draw() {
    for (const editor of vs.window.visibleTextEditors) this.inline.show(editor, this.projects);
  }

  async refresh(project?: Project) {
    await Promise.all((project ? [project] : this.projects).map((current) => current.refresh()));
    this.tree.update(this.projects);
    this.draw();
    await vs.commands.executeCommand(
      'setContext',
      'stopslop.ready',
      this.projects.some((item) => item.initialized),
    );
  }

  project(uri: vs.Uri) {
    const project = projectAt(this.projects, uri);
    if (!project) throw new Error('Open the project folder in VS Code first.');
    return project;
  }

  async choose() {
    const active = vs.window.activeTextEditor?.document.uri;
    if (active) {
      const match = projectAt(this.projects, active);
      if (match) return match;
    }
    if (this.projects.length === 1) return this.projects[0];
    const choice = await vs.window.showWorkspaceFolderPick({
      placeHolder: 'Choose a Stopslop project',
    });
    if (choice) return this.project(choice.uri);
  }

  entry(ref: Reference) {
    const project = this.projects.find((item) => item.root === ref.root);
    if (!project) throw new Error('Open the project containing this note.');
    const { id, revision } = 'note' in ref ? ref.note : ref;
    const entry = project.entries.find((item) => item.note.id === id);
    if (!entry && project.unscoped.some((note) => note.id === id)) {
      throw new Error('This note is read-only. ' + scopeHelp);
    }
    if (!entry || revision !== entry.note.revision) {
      throw new Error('The note changed. Refresh notes and try again.');
    }
    return { entry, project };
  }

  async editorNote(resource?: vs.Uri) {
    const editor = vs.window.activeTextEditor;
    if (!editor || (resource && resource.toString() !== editor.document.uri.toString())) {
      throw new Error('Open the annotated file in the editor.');
    }
    const project = this.project(editor.document.uri);
    if (project.error) throw new Error(project.error);
    return chooseNote(project, editor);
  }

  async annotate(mode: Mode, resource?: vs.Uri | Shortcut, options?: Shortcut) {
    const clicked = resource instanceof vs.Uri;
    const args = clicked ? options : resource;
    let uri = currentUri(mode, clicked ? resource : undefined);
    if (mode === 'directory' && !(await stat(uri.fsPath)).isDirectory())
      uri = vs.Uri.file(dirname(uri.fsPath));
    const project = this.project(uri);
    const added = await addNote(project, uri, mode, args ?? {});
    if (!added) return;
    const saved = '$(check) Saved Stopslop note #' + added.id;
    if (added.scope === 'unknown') {
      vs.window.setStatusBarMessage(saved + ' · Read-only. ' + scopeHelp, 6000);
    } else {
      vs.window.setStatusBarMessage(saved, 2600);
    }
    await this.refresh(project);
    return added;
  }

  dispose() {
    for (const item of this.listeners) item.dispose();
    this.inline.dispose();
    this.tree.dispose();
    this.checks.dispose();
  }
}

function watch(session: Session, project: Project) {
  let timer: NodeJS.Timeout | undefined;
  let lint: NodeJS.Timeout | undefined;
  const refresh = () => {
    clearTimeout(timer);
    timer = setTimeout(() => void session.refresh(project), 260);
  };
  const db = vs.workspace.createFileSystemWatcher(
    new vs.RelativePattern(project.uri, 'stopslop/stopslop.db{,-wal}'),
  );
  const changed = async (uri: vs.Uri) => {
    // Opening SQLite read-only can briefly create an empty WAL. Ignore those events.
    if (!uri.fsPath.endsWith('-wal') || (await stat(uri.fsPath).catch(() => undefined))?.size)
      refresh();
  };
  db.onDidCreate(changed);
  db.onDidChange(changed);
  db.onDidDelete((uri) => {
    if (!uri.fsPath.endsWith('-wal')) refresh();
  });
  const check = () => {
    void session.checks
      .run(project, false)
      .catch((error) => vs.window.setStatusBarMessage(titlePrefix + errorMessage(error), 6000));
  };
  const saves = vs.workspace.onDidSaveTextDocument(({ uri }) => {
    if (projectAt(session.projects, uri) !== project) return;
    if (project.entries.length) refresh();
    if (!setting<boolean>(uri, 'checkOnSave')) return;
    clearTimeout(lint);
    lint = setTimeout(check, 650);
  });
  return vs.Disposable.from(
    db,
    saves,
    new vs.Disposable(() => {
      clearTimeout(timer);
      clearTimeout(lint);
    }),
  );
}

function commands(session: Session, context: vs.ExtensionContext) {
  function register<A extends unknown[]>(name: string, handler: (...args: A) => unknown) {
    context.subscriptions.push(
      vs.commands.registerCommand('stopslop.' + name, async (...args: A) => {
        try {
          return await handler(...args);
        } catch (error) {
          void vs.window.showErrorMessage(titlePrefix + errorMessage(error));
          return undefined;
        }
      }),
    );
  }
  const modes = {
    annotate: 'auto',
    annotateFunction: 'function',
    annotateFile: 'file',
    annotateFolder: 'directory',
  } as const;
  for (const [command, mode] of Object.entries(modes)) {
    register(command, session.annotate.bind(session, mode));
  }
  register('openNote', (ref: Reference) => openNote(session.entry(ref).entry));
  register('refresh', () => session.refresh());
  register('showNotes', async () => {
    await session.refresh();
    if (!session.projects.some((item) => item.initialized)) {
      throw new Error('Add a note first to initialize Stopslop.');
    }
    await vs.commands.executeCommand('stopslop.notes.focus');
  });
  register('edit', async (ref: Reference) => {
    const { project, entry } = session.entry(ref);
    const saved = await editNote(project, entry);
    await session.refresh(project);
    return saved;
  });
  register('remove', async (ref?: Reference | vs.Uri) => {
    const target = !ref || ref instanceof vs.Uri ? await session.editorNote(ref) : ref;
    if (!target) return;
    const { project, entry } = session.entry(target);
    try {
      if (await removeNote(project, entry)) {
        vs.window.setStatusBarMessage('$(check) Deleted Stopslop note #' + entry.note.id, 2600);
      }
    } finally {
      await session.refresh(project);
    }
  });
  register('copyFeedback', async (ref?: Reference) => {
    if (ref) return copyNotes([session.entry(ref).entry.note]);
    const project = await session.choose();
    if (!project) return;
    await session.refresh(project);
    if (project.error) throw new Error(project.error);
    return copyNotes(
      project.entries.map((entry) => entry.note),
      project.unscoped.length,
    );
  });
  register('check', async () => {
    const project = await session.choose();
    if (project)
      await vs.window.withProgress(
        {
          location: vs.ProgressLocation.Window,
          title: titlePrefix + 'Checking project',
        },
        () => session.checks.run(project, true),
      );
  });
}

export async function activate(context: vs.ExtensionContext) {
  if (!vs.workspace.isTrusted) return;
  const session = new Session();
  const refresh = () => void session.refresh();
  context.subscriptions.push(
    session,
    vs.window.registerTreeDataProvider('stopslop.notes', session.tree),
    vs.window.registerFileDecorationProvider(session.tree),
    vs.window.onDidChangeVisibleTextEditors(() => session.draw()),
    vs.window.onDidChangeWindowState(({ focused }) => {
      if (focused) refresh();
    }),
    vs.workspace.onDidChangeWorkspaceFolders(() => session.connect()),
    vs.workspace.onDidChangeConfiguration((event) => {
      if (event.affectsConfiguration('stopslop.executable')) refresh();
    }),
    vs.workspace.onDidCreateFiles(refresh),
    vs.workspace.onDidDeleteFiles(refresh),
    vs.workspace.onDidRenameFiles(refresh),
    vs.workspace.onDidChangeTextDocument(({ document }) => {
      for (const editor of vs.window.visibleTextEditors) {
        if (editor.document === document) session.inline.show(editor, session.projects);
      }
    }),
  );
  commands(session, context);
  await session.connect();
}
