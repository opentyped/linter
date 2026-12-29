const { test } = require('node:test');
const assert = require('node:assert/strict');
const { execFileSync, spawnSync } = require('node:child_process');
const { existsSync, mkdtempSync, rmSync, writeFileSync } = require('node:fs');
const { tmpdir } = require('node:os');
const { join, resolve } = require('node:path');
const { Stopslop } = require('../dist/cli.js');

const bin = process.env.STOPSLOP_BIN || resolve(__dirname, '../../../../target/debug/stopslop');
const lines = {
  path: 'code notes.txt',
  scope: 'lines',
  start_line: 1,
  end_line: 2,
  group: '--help',
  note: '--help',
};

function fixture(t) {
  const root = mkdtempSync(join(tmpdir(), 'stopslop vscode-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  execFileSync('git', ['init', '-q'], { cwd: root });
  writeFileSync(join(root, lines.path), 'first\nsecond\n');
  return new Stopslop(root, bin);
}

function run(cli, ...args) {
  return JSON.parse(execFileSync(bin, ['--json', ...args], { cwd: cli.root, encoding: 'utf8' }));
}

test('init leaves seeding explicit, and edits and deletes use the reviewed revision', async (t) => {
  const cli = fixture(t);
  await cli.init();
  const unseeded = spawnSync(bin, ['--json', 'workflow', 'list'], {
    cwd: cli.root,
    encoding: 'utf8',
  });
  assert.match(JSON.parse(unseeded.stderr).message, /stopslop seed/);
  run(cli, 'seed');
  const { run: workflow_id } = run(cli, 'workflow', 'start', 'design', 'Review notes');
  const saved = await cli.save({ ...lines, workflow_id });
  assert.equal(saved.note, '--help');
  assert.equal(saved.group, '--help');
  assert.equal(saved.workflow_id, workflow_id);

  const note = '--help\n$(touch injected); `touch injected` "quoted" $HOME 👋';
  const edited = await cli.save({ ...saved, note });
  assert.equal(existsSync(join(cli.root, 'injected')), false);
  assert.equal(edited.note, note);
  assert.equal(edited.workflow_id, workflow_id);
  assert.notEqual(edited.revision, saved.revision);
  await assert.rejects(cli.save(saved), /changed, read it again/);
  await assert.rejects(cli.delete(saved), /changed, read it again/);
  assert.deepEqual(await cli.list(), [edited]);
  await cli.delete(edited);
  assert.deepEqual(await cli.list(), []);
});

test('file and root directory reviews retain the current source revision', async (t) => {
  const cli = fixture(t);
  await cli.init();
  for (const [scope, path] of [
    ['file', lines.path],
    ['directory', '.'],
  ]) {
    const source_revision = scope === 'directory' ? await cli.directoryRevision(path) : undefined;
    const draft = { path, scope, group: 'review', note: 'Inspect', source_revision };
    const saved = await cli.save(draft);
    assert.equal(saved.scope, scope);
    assert.ok(saved.source_revision);
    assert.ok(!('start_line' in saved) && !('end_line' in saved));
    writeFileSync(join(cli.root, lines.path), scope);
    if (scope === 'directory') await assert.rejects(cli.save(draft), /source changed/);
    const notes = await cli.list();
    assert.equal(notes.length, 1);
    const [stale] = notes;
    assert.equal(stale.stale, true);
    assert.notEqual(stale.source_revision, saved.source_revision);
    await assert.rejects(
      cli.save({ ...stale, source_revision: saved.source_revision }),
      /source changed/,
    );
    const updated = await cli.save(stale);
    assert.equal(updated.stale, false);
    assert.equal(updated.source_revision, stale.source_revision);
    await cli.delete(updated);
  }
});

test('list follows byte-limited pages in source order', async (t) => {
  const cli = fixture(t);
  await cli.init();
  const saved = [];
  for (const char of ['📝', '🌍', '🦊'])
    saved.push(await cli.save({ ...lines, note: char.repeat(4000) }));
  assert.ok(run(cli, 'annotations', 'read').next);
  assert.deepEqual(await cli.list(), saved);
});

test('check returns findings on exit 1 and a clean report after formatting', async (t) => {
  const cli = fixture(t);
  await cli.init();
  const spec = 'stopslop/stopslop.spec';
  writeFileSync(
    join(cli.root, spec),
    'layer   "app"  "code notes.txt"  {   describe std "test" }\n',
  );
  run(cli, 'lock');
  const { findings } = await cli.check();
  assert.equal(findings[0].path, spec);
  assert.equal(findings[0].rule, 'spec');
  run(cli, 'fmt');
  assert.deepEqual(await cli.check(), { findings: [], unasked: [] });
});

test('explicit first-line notes remain editable and deletable', async (t) => {
  const cli = fixture(t);
  await cli.init();
  const saved = await cli.save({ ...lines, end_line: 1 });
  const [first] = await cli.list();
  assert.deepEqual(first, saved);
  assert.equal(first.scope, 'lines');
  const edited = await cli.save({ ...first, note: 'Changed' });
  assert.equal(edited.note, 'Changed');
  await cli.delete(edited);
  assert.deepEqual(await cli.list(), []);
});
