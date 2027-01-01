import assert from 'node:assert/strict';
import { test } from 'node:test';
import { mountHistory } from './run-history.mjs';
import { button, click, reviewRun, setup, summary, until } from './studio.mjs';

const renderComponent = await setup();

test('a stale approval requires a matching brief and a new review before another decision', async (t) => {
  const task = 'design/approval';
  const assignment = 'approval-7';
  const { run, stage } = reviewRun();
  stage.consolidation = 'combine';
  stage.assignments = [
    {
      id: assignment,
      name: 'owner',
      objective: 'Review the proposed changes',
      context: 'project',
      role: 'group',
      scope: [],
      status: 'ready',
      tasks: [{ position: 1, task, alias: task, attempts: [] }],
    },
  ];
  const brief = {
    assignment,
    run: run.id,
    stage: stage.name,
    position: 1,
    task: { id: task },
    approval: 'a'.repeat(64),
    inputs: {
      proposal: { id: 21, name: 'proposal', kind: 'data', size: 14, object: '1'.repeat(64) },
    },
  };
  const writes = [];
  const pages = [];
  const { onProjectChange } = await mountHistory(
    t,
    renderComponent,
    run.id,
    (path, body, method) => {
      if (path === '/api/runs') return Response.json([summary(run)]);
      if (path === '/api/runs/7') return Response.json(run);
      if (path === '/api/assignments/approval-7/brief') return Response.json(brief);
      if (path === '/api/outputs/21/pages' || path === '/api/outputs/22/pages') {
        pages.push([path, body]);
        return Response.json({ text: body.output === 21 ? 'First proposal' : 'Revised proposal' });
      }
      writes.push([method, path, body]);
      if (writes.length === 1)
        return Response.json(
          { kind: 'aborted', message: 'Review the exact proposal before approving' },
          { status: 409 },
        );
      run.status = 'complete';
      stage.status = 'complete';
      stage.assignments[0].status = 'complete';
      stage.assignments[0].tasks[0].attempts.push({
        id: 1,
        verdict: 'passed',
        at: run.started_at + 1,
        verification: { checks: [] },
        outputs: [],
      });
      return Response.json(run);
    },
  );

  await until(() => button('Review proposal'));
  await click('Review proposal');
  await until(() => document.body.textContent.includes('First proposal'));
  await click('Approve exact proposal');
  assert.match(document.querySelector('[role=alert]').textContent, /Review the exact proposal/);
  assert.ok(button('Approve exact proposal').disabled);
  assert.deepEqual(writes, [
    ['POST', '/api/assignments/approval-7/approvals', { assignment, digest: brief.approval }],
  ]);
  assert.equal(onProjectChange.mock.callCount(), 0);
  await click('Close');

  brief.run = 8;
  await click('Refresh status');
  await until(() => document.body.textContent.includes('Assignment changed'));
  assert.equal(button('Review proposal'), undefined);
  assert.equal(button('Agent instructions'), undefined);
  brief.run = run.id;
  brief.approval = 'b'.repeat(64);
  brief.inputs.proposal = { ...brief.inputs.proposal, id: 22, object: '2'.repeat(64), size: 16 };
  await click('Refresh status');
  await until(() => button('Review proposal'));
  assert.equal(writes.length, 1);
  assert.equal(pages.length, 1);
  await click('Review proposal');
  await until(() => document.body.textContent.includes('Revised proposal'));
  assert.doesNotMatch(document.body.textContent, /First proposal/);
  assert.deepEqual(pages, [
    ['/api/outputs/21/pages', { output: 21, offset: 0 }],
    ['/api/outputs/22/pages', { output: 22, offset: 0 }],
  ]);
  assert.equal(writes.length, 1);
  await click('Approve exact proposal');
  await until(() => !button('Review proposal') && button('Tasks and results'));
  await click('Tasks and results');
  await until(() => document.querySelector('[data-state=complete]'));
  assert.equal(writes.length, 2);
  assert.deepEqual(writes[1], [
    'POST',
    '/api/assignments/approval-7/approvals',
    { assignment, digest: brief.approval },
  ]);
  assert.equal(button('Review proposal'), undefined);
  assert.equal(onProjectChange.mock.callCount(), 1);
});
