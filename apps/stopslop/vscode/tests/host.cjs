// Run with --extensionTestsPath only on a disposable host with its own clipboard
// (e.g. Docker with Xvfb). Set STOPSLOP_TEST_DISPOSABLE=1 there.
const assert = require('node:assert/strict');
const { execFileSync } = require('node:child_process');
const fs = require('node:fs');
const path = require('node:path');
const { setTimeout: delay } = require('node:timers/promises');
const vs = require('vscode');

const run = (name, ...args) => vs.commands.executeCommand('stopslop.' + name, ...args);
const timeoutMs = 15_000;

function disposableRoot() {
  assert.ok(
    process.env.STOPSLOP_TEST_DISPOSABLE === '1',
    'Set STOPSLOP_TEST_DISPOSABLE=1 only on a disposable host with an isolated clipboard',
  );
  const folders = vs.workspace.workspaceFolders;
  assert.ok(folders?.length === 1 && folders[0].uri.scheme === 'file', 'Open one local folder');
  const root = folders[0].uri.fsPath;
  assert.ok(
    path.basename(root).startsWith('stopslop-test-') &&
      fs.lstatSync(root).isDirectory() &&
      !fs.readdirSync(root).length,
    'Open an empty disposable workspace named stopslop-test-*',
  );
  return root;
}

async function fixture(root, created) {
  const cli = (...args) =>
    JSON.parse(
      execFileSync(process.env.STOPSLOP_BIN ?? 'stopslop', ['--json', ...args], {
        cwd: root,
        encoding: 'utf8',
      }),
    );
  try {
    execFileSync('git', ['init', '-q'], { cwd: root });
    cli('init');
    fs.mkdirSync(path.join(root, 'auth'));
  } finally {
    // Track even a partial init, before yielding to the rest of the host.
    created.push(...fs.readdirSync(root));
  }
  const file = 'auth/login.ts';
  const uri = vs.Uri.file(path.join(root, file));
  const source = [
    'export function login(token: string) {',
    '  function parse() {',
    '    return token.trim();',
    '  }',
    '  return parse();',
    '}',
    '',
  ].join('\r\n');
  fs.writeFileSync(uri.fsPath, source);
  const doc = await vs.workspace.openTextDocument(uri);
  const editor = await vs.window.showTextDocument(doc);
  const ext = vs.extensions.getExtension('opentyped.stopslop');
  assert.ok(ext);
  await ext.activate();
  await run('refresh');
  return { root, cli, uri, source, editor, file };
}

async function checkFeedback(matches, message, ...args) {
  const { clipboard } = vs.env;
  try {
    // Never read or save the previous clipboard. A failed copy must fail on its own.
    await clipboard.writeText('');
    await run('copyFeedback', ...args);
    assert.ok(matches(await clipboard.readText()), message);
  } finally {
    await clipboard.writeText('');
  }
}

async function targets({ root, cli, uri, source, editor, file }) {
  const symbol = new vs.DocumentSymbol(
    'login',
    '',
    vs.SymbolKind.Function,
    new vs.Range(0, 0, 5, 1),
    new vs.Range(0, 16, 0, 21),
  );
  symbol.children.push(
    new vs.DocumentSymbol(
      'parse',
      '',
      vs.SymbolKind.Function,
      new vs.Range(1, 2, 3, 3),
      new vs.Range(1, 11, 1, 16),
    ),
  );
  const provider = vs.languages.registerDocumentSymbolProvider(
    { scheme: 'file', pattern: '**/auth/login.ts' },
    { provideDocumentSymbols: () => [symbol] },
  );
  try {
    editor.selection = new vs.Selection(2, 7, 2, 7);
    const fn = await run('annotateFunction', { message: 'Validate the token before use.' });
    assert.ok(fn, 'Function annotation missing');
    assert.deepEqual([fn.path, fn.start_line, fn.end_line], [file, 2, 4]);
    editor.selection = new vs.Selection(3, 0, 2, 0);
    const selection = await run('annotate', { preset: 1 });
    assert.deepEqual([selection.start_line, selection.end_line], [3, 3]);
    assert.equal(selection.note, vs.workspace.getConfiguration('stopslop', uri).get('presets')[0]);
    const fileNote = await run('annotateFile', uri, {
      message: 'Separate parsing from authorization.',
    });
    assert.equal(fileNote.scope, 'file');
    assert.ok(!('start_line' in fileNote));
    const folder = await run('annotateFolder', vs.Uri.file(path.join(root, 'auth')), {
      message: 'Keep authentication outside HTTP.',
    });
    assert.equal(folder.scope, 'directory');
    assert.equal(folder.path, 'auth');
    const notes = cli('annotations', 'read').annotations;
    assert.equal(notes.length, 4);
    assert.ok(notes.every((n) => !n.stale && n.group === 'review'));
    assert.equal(fs.readFileSync(uri.fsPath, 'utf8'), source);
    await run('openNote', { root, id: fn.id, revision: fn.revision });
    assert.equal(editor.selection.start.line, 1);
    assert.equal(editor.selection.end.line, 3);
    await run('showNotes');
    await checkFeedback(
      (text) => notes.every((n) => text.includes(n.note)),
      'Workspace feedback omitted an annotation',
    );
    await checkFeedback(
      (text) =>
        text.includes(folder.note) &&
        [fn, selection, fileNote].every((n) => !text.includes(n.note)),
      'Scoped feedback should include only the folder annotation',
      { root, id: folder.id, revision: folder.revision },
    );
    console.log('PASS selection, function, file, folder, tree, agent handoff');
  } finally {
    provider.dispose();
  }
}

// VS Code exposes no picker-ready event. Retry the workbench input until the
// extension command settles, including cancellation with an undefined result.
async function drivePicker(action, input) {
  const pending = Symbol();
  const deadline = Date.now() + timeoutMs;
  let sent = false;
  try {
    for (;;) {
      const result = await Promise.race([action, delay(100, pending)]);
      if (result !== pending) {
        assert.ok(sent, 'Command completed before picker input ' + input);
        return result;
      }
      if (Date.now() >= deadline) assert.fail('Timed out waiting for picker ' + input);
      await vs.commands.executeCommand('workbench.action.' + input);
      sent = true;
    }
  } catch (error) {
    await vs.commands.executeCommand('workbench.action.closeQuickOpen');
    throw error;
  }
}

async function picker({ cli, editor }) {
  await vs.window.showTextDocument(editor.document);
  editor.selection = new vs.Selection(4, 2, 4, 15);
  const read = () => cli('annotations', 'read').annotations;
  const before = read();
  await drivePicker(run('annotate'), 'closeQuickOpen');
  assert.deepEqual(read(), before);
  const preset = await drivePicker(run('annotate'), 'acceptSelectedQuickOpenItem');
  const expected = vs.workspace.getConfiguration('stopslop', editor.document.uri).get('presets')[0];
  const after = read();
  assert.equal(after.length, before.length + 1);
  assert.ok(after.some((n) => n.id === preset.id && n.note === expected && n.start_line === 5));
  console.log('PASS escape cancels, enter saves a preset once');
}

async function removal({ cli, editor, uri }) {
  await vs.window.showTextDocument(editor.document);
  editor.selection = new vs.Selection(2, 7, 2, 7);
  const before = cli('annotations', 'read').annotations;
  await drivePicker(run('remove', uri), 'closeQuickOpen');
  assert.deepEqual(cli('annotations', 'read').annotations, before);
  console.log('PASS canceling editor deletion preserves overlapping notes');
}

async function invalidation({ root, cli, editor, file, source }) {
  const other = path.join(root, 'auth', 'new.ts');
  fs.writeFileSync(other, 'export const y = 2;');
  await run('refresh');
  assert.deepEqual(
    cli('annotations', 'read', '--stale=true').annotations.map((n) => n.scope),
    ['directory'],
  );
  fs.unlinkSync(other);
  const doc = editor.document;
  assert.ok(
    await editor.edit((edit) =>
      edit.insert(doc.lineAt(doc.lineCount - 1).range.end, '// appended\n'),
    ),
  );
  assert.ok(await doc.save());
  await run('refresh');
  const stale = cli('annotations', 'read', '--stale=true').annotations;
  assert.deepEqual(stale.map((n) => n.scope).sort(), ['directory', 'file']);
  await checkFeedback(
    (text) => /\b(?:stale|changed|outdated)\b/i.test(text),
    'Feedback should flag stale annotations',
  );
  fs.writeFileSync(path.join(root, file), source);
  console.log('PASS folder membership and append invalidate only affected targets');
}

async function diagnostics({ root, cli }) {
  const spec = vs.Uri.file(path.join(root, '.stopslop', 'stopslop.spec'));
  async function checkUntil(matches, message) {
    await run('check');
    const deadline = Date.now() + timeoutMs;
    while (!matches(vs.languages.getDiagnostics(spec).filter((d) => d.source === 'Stopslop'))) {
      if (Date.now() >= deadline) assert.fail(message);
      await delay(50);
    }
  }
  fs.writeFileSync(spec.fsPath, '');
  cli('lock');
  await checkUntil(
    (findings) => findings.some((issue) => issue.code === 'spec'),
    'Timed out waiting for the spec diagnostic',
  );
  cli('fmt');
  await checkUntil((findings) => !findings.length, 'Timed out waiting for diagnostics to clear');
  console.log('PASS Problems appear and clear after correction');
}

exports.run = async () => {
  const root = disposableRoot();
  const created = [];
  try {
    const sample = await fixture(root, created);
    await targets(sample);
    await picker(sample);
    await removal(sample);
    await invalidation(sample);
    await diagnostics(sample);
  } finally {
    for (const entry of created) {
      fs.rmSync(path.join(root, entry), { recursive: true, force: true });
    }
  }
  console.log('PASS Stopslop VS Code host ' + vs.version);
};
