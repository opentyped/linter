import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { runnerImport } from 'vite';

const {
  module: { Status },
} = await runnerImport('./src/_components/studio/runs.tsx', {
  resolve: { alias: { '@': process.cwd() + '/src' } },
});

function buttons(operation, marks) {
  const task = { id: 'design/step', skills: [] };
  const item = { task, lessons: [], operation, position: 1, status: 'pending' };
  const run = { id: 1, items: [item], marks };
  const html = renderToStaticMarkup(createElement(Status, { run }));
  return [...html.matchAll(/>([^<>]+)<\/button>/g)].map((match) => match[1]);
}

test('the run form only shows ordinary marks offered by the server', () => {
  assert.deepEqual(buttons(null, ['blocked']), ['Block']);
  assert.deepEqual(buttons('interview', ['done', 'active']), ['Done', 'Mark active']);
});

test('a custom approval gets an explicit action without Done or Skip', () => {
  assert.deepEqual(buttons('approval', ['blocked', 'active']), [
    'Approve task',
    'Block',
    'Mark active',
  ]);
});

test('apply requires approval of the latest nonblank proposal before this step', async () => {
  const {
    module: { proposalFor },
  } = await runnerImport('./src/_components/studio/model.ts', {
    resolve: { alias: { '@': process.cwd() + '/src' } },
  });
  const proposal = { position: 1, operation: 'proposal', note: 'first', status: 'done' };
  const approval = { position: 2, operation: 'approval', note: 'yes', status: 'done' };
  const revised = { ...proposal, position: 3, note: 'second' };
  const apply = (...items) => proposalFor({ items }, { position: 5 });
  assert.match(apply({ ...proposal, note: ' ' }, approval).refusal, /approval/);
  assert.match(apply(proposal, { ...approval, note: ' ' }).refusal, /approval/);
  assert.match(apply(proposal, { ...approval, status: 'skipped' }).refusal, /approval/);
  assert.match(
    apply(proposal, approval, revised, { ...approval, position: 6 }).refusal,
    /approval/,
  );
  const paused = proposalFor({ items: [proposal, approval] }, { position: 5, status: 'blocked' });
  assert.match(paused.refusal, /active/);
  assert.deepEqual(apply(proposal, approval, revised, { ...approval, position: 4 }), {
    text: 'second',
  });
});
