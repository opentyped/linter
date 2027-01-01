import assert from 'node:assert/strict';
import { test } from 'node:test';

import { mountHistory } from './run-history.mjs';
import {
  button,
  click,
  finishGroup,
  finishStage,
  reviewRun,
  setup,
  summary,
  until,
} from './studio.mjs';

const renderComponent = await setup();
const dialog = () => document.querySelector('[role=dialog]');
const code = () => dialog()?.querySelector('pre');
const first = 'diff --git a/x b/x\n--- a/x\n+++ b/x\n@@ -1 +1 @@\n-<em>old</em>\r\n+\té';
const second = '<em>new</em>  \n+++ code\n\\ No newline at end of file';
const boundary = Buffer.byteLength(first);

/**
 * @typedef {{offset: number, summary?: boolean, stage?: number}} PageRequest
 * @param {(path: string, body: PageRequest) => {text: string, next?: number} | undefined} respond
 */
async function mount(t, respond) {
  const fixture = reviewRun();
  finishGroup(fixture);
  finishStage(fixture);
  const { run } = fixture;

  /** @param {string} path @param {PageRequest} body */
  function read(path, body) {
    if (path === '/api/runs') return [summary(run)];
    if (path === '/api/runs/7') return run;
    return respond(path, body);
  }

  await mountHistory(t, renderComponent, run.id, read);
  await until(() => button('Review and apply'));
  return fixture;
}

void test('reviewing a split patch preserves byte offsets, literal source and consent across navigation', async (t) => {
  const offsets = [];
  const { stage } = await mount(t, (path, body) => {
    if (path !== '/api/runs/7/diffs') return;
    offsets.push(body.offset);
    return body.offset ? { text: second } : { text: first, next: boundary };
  });
  await click('Review and apply');
  await until(code);
  const snapshot = [...dialog().querySelectorAll('details')].find(
    (entry) => entry.querySelector('code').textContent === stage.snapshot,
  );
  assert.equal(snapshot.open, false);
  assert.match(snapshot.querySelector('summary').textContent, /^Final snapshot · [a-f0-9]{9}$/);
  assert.equal(code().textContent, first);
  assert.equal(code().querySelector('em'), null);
  assert.equal(code().querySelector('[data-tone=file]').textContent, 'diff --git a/x b/x');
  assert.equal(code().querySelectorAll('[data-tone=path]').length, 2);
  assert.equal(code().querySelector('[data-tone=hunk]').textContent, '@@ -1 +1 @@');
  assert.equal(code().querySelector('[data-tone=D]').textContent, '-<em>old</em>\r');
  assert.ok(button('Apply unstaged').disabled);
  await click('Disable wrapping');
  await click('Next page');
  await until(() => !button('Apply unstaged').disabled);
  assert.equal(code().textContent, second);
  assert.equal(code().querySelector('em'), null);
  assert.equal(code().querySelectorAll('[data-tone=A]').length, 2);
  assert.ok(button('Wrap lines'));
  await click('Previous');
  await until(() => button('Next page'));
  assert.ok(button('Apply unstaged').disabled);
  assert.equal(code().textContent, first);
  assert.deepEqual(offsets, [0, boundary, 0]);
});

void test('trace a changed path to the exact patch and coordinator handoff without applying', async (t) => {
  const files = 'A\tnew file\nM\tx\nD\told file\nR091\tfrom\tto\n';
  const handoff = JSON.stringify({ next: 'Owner', action: 'Ran checks', decision: 'Keep <x>' });
  await mount(t, (path, body) => {
    if (path === '/api/runs/7/diffs' && body.stage === 1)
      return { text: body.summary ? files : first };
    if (path === '/api/outputs/23/pages') return { text: first + second };
    if (path === '/api/outputs/25/pages') return { text: handoff };
  });
  await click('Stage diff');
  await until(code);
  await click('Files');
  await until(() => code()?.textContent === files);
  assert.equal(code().textContent, files);
  assert.match(dialog().textContent, /Added 1 · Modified 1 · Deleted 1 · Renamed 1/);
  await click('Close');
  await click('Tasks and results');
  await click('Fixes');
  await until(code);
  assert.equal(code().textContent, first + second);
  assert.equal(code().querySelectorAll('[data-tone=A]').length, 2);
  assert.ok(!button('Apply unstaged'));
  await click('Close');
  await click('Tasks and results');
  await click('Handoff');
  await until(() => dialog()?.querySelector('dl'));
  assert.deepEqual(
    [...dialog().querySelectorAll('dt, dd')].map((node) => node.textContent),
    ['Decision', 'Keep <x>', 'Action', 'Ran checks', 'Next', 'Owner'],
  );
  assert.equal(code().closest('details').open, false);
  assert.equal(code().textContent, handoff);
  assert.ok(!button('Approve exact proposal'));
});
