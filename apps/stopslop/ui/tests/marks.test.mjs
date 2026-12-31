import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  api,
  button,
  change,
  click,
  field,
  finishGroup,
  finishStage,
  reviewRun,
  setup,
  studio,
  summary,
  until,
} from './studio.mjs';

const renderComponent = await setup();
const vite = await studio();
const { Studio } = await vite.ssrLoadModule('/src/_components/studio/index.tsx');

const dialog = () => document.querySelector('[role=dialog]');
const entries = () => [...document.querySelectorAll('button[aria-current]')];
const list = ['GET', '/api/runs', null];
const detail = ['GET', '/api/runs/7', null];
const briefRead = ['GET', '/api/assignments/dialog-7/brief', null];
const page = (output, offset = 0) => [
  'POST',
  '/api/outputs/' + output + '/pages',
  { output, offset },
];

async function mount(t, fixture, respond, others = []) {
  const changed = t.mock.fn();
  const calls = api(t, (path, body, method) => {
    const rows = [fixture, ...others];
    if (path === '/api/runs' && method === 'GET') return rows.map(({ run }) => summary(run));
    for (const { run, brief } of rows) {
      if (path === '/api/runs/' + run.id && method === 'GET') return run;
      if (path === '/api/assignments/' + brief.assignment + '/brief') return brief;
    }
    return respond?.(path, body, method);
  });
  await renderComponent(t, Studio)({ views: ['run'], onProjectChange: changed });
  await until(() => button('Run diff'));
  return { calls, changed };
}

test('run history filters by ID, request, mode and status without losing the open assignment', async (t) => {
  const previous = reviewRun(6);
  finishGroup(previous);
  finishStage(previous);
  previous.run.request = 'Repair focus on Settings.';
  const { calls } = await mount(t, reviewRun(), undefined, [previous]);
  await until(() => button('Agent instructions'));
  assert.equal(entries().length, 2);
  assert.equal(entries()[0].getAttribute('aria-current'), 'true');
  assert.match(entries()[0].textContent, /dialogs · active#7 · full · 0\/1/);
  const search = (text) => change(field('Find a run'), text);
  await search(' full ');
  assert.equal(entries().length, 2);
  await search('  sEtTings ');
  assert.equal(entries().length, 1);
  assert.equal(entries()[0].getAttribute('aria-current'), 'false');
  assert.match(entries()[0].textContent, /dialogs · review#6 · full · 1\/1/);
  assert.ok(button('Agent instructions'));
  await search('review');
  assert.equal(entries().length, 1);
  await click(entries()[0]);
  await until(() => button('Review and apply'));
  assert.ok(!button('Agent instructions'));
  assert.equal(entries()[0].getAttribute('aria-current'), 'true');
  await search('missing');
  assert.match(document.body.textContent, /No matching runs/);
  await search('#7');
  assert.equal(entries().length, 1);
  assert.equal(entries()[0].getAttribute('aria-current'), 'false');
  assert.deepEqual(calls, [list, detail, briefRead, ['GET', '/api/runs/6', null]]);
});

test('an empty run history leads back to workflow selection without loading a detail', async (t) => {
  const calls = api(t, (path) => (path === '/api/runs' ? [] : undefined));
  await renderComponent(t, Studio)({ views: ['run'] });
  await until(() => document.body.textContent.includes('No runs yet'));
  const link = document.querySelector('a[href="#/workflows"]');
  assert.equal(link.textContent, 'Browse workflows');
  assert.match(document.body.textContent, /Ask your agent to run a workflow/);
  assert.deepEqual(calls, [list]);
});

test('delegate only the active brief, inspect frozen instructions and suppress delegation after a stale refresh', async (t) => {
  const fixture = reviewRun();
  const { brief, group } = fixture;
  const { calls } = await mount(t, fixture, (path) => {
    if (path === '/api/runs/7/previews/repair')
      return {
        scope: 'Repair dialogs · full',
        assignments: [
          {
            group: group.name,
            objective: group.objective,
            position: 2,
            task: brief.task,
            lessons: [],
          },
        ],
      };
  });
  await until(() => button('Agent instructions'));
  assert.match(document.body.textContent, /2 parallel groups · compare/);
  assert.equal(document.querySelectorAll('[data-live=true]').length, 1);
  assert.ok(!button('Review and apply'));
  const copy = t.mock.method(navigator.clipboard, 'writeText', async () => {});
  await click('Agent instructions');
  await click('Copy trusted harness instructions');
  await click('Copy isolated delegate instructions');
  const [harness, delegate] = copy.mock.calls.map((call) => call.arguments[0]);
  assert.deepEqual(
    [...dialog().querySelectorAll('pre')].map((pre) => pre.textContent),
    [harness, delegate],
  );
  assert.match(harness, /workflow_claim.*"dialog-7".*same agent "reader"/);
  assert.match(harness, /mcp -C \/project --assignment dialog-7/);
  assert.ok(harness.endsWith(JSON.stringify(brief, null, 2)));
  assert.match(delegate, /^Call workflow_brief with no arguments/);
  assert.match(delegate, /workflow_submit/);
  assert.doesNotMatch(
    delegate,
    /workflow_claim|workflow_consolidate|--assignment|reader|dialog-7|button-7/,
  );
  assert.ok(!delegate.includes(brief.request));
  assert.ok(!delegate.includes(brief.task.instructions));
  await click('Close');
  await click('Stage instructions');
  await until(
    () => dialog()?.textContent.includes('Frozen instructions') && dialog().querySelector('pre'),
  );
  assert.match(dialog().textContent, /dialog · 2. ui\/repair/);
  assert.ok(dialog().textContent.includes(brief.task.instructions));
  assert.ok(dialog().textContent.includes(JSON.stringify(brief.task.outputs, null, 2)));
  await click('Close');
  brief.position = 1;
  await click('Refresh status');
  await until(() => document.body.textContent.includes('Assignment changed'));
  assert.ok(!button('Agent instructions'));
  assert.deepEqual(calls, [
    list,
    detail,
    briefRead,
    ['GET', '/api/runs/7/previews/repair', null],
    list,
    detail,
    briefRead,
  ]);
});

function reviewed() {
  const fixture = reviewRun();
  const { group, run } = fixture;
  group.tasks[1].attempts.push({
    id: 12,
    at: run.started_at + 200,
    verdict: 'rejected',
    verification: { reason: 'Missing focus' },
    outputs: [],
  });
  finishGroup(fixture);
  finishStage(fixture);
  return fixture;
}

test('inspect prior rejection, accepted evidence and the exact group and stage snapshots', async (t) => {
  const { calls } = await mount(t, reviewed(), (path, body) => {
    if (path === '/api/outputs/22/pages') return { text: '{"focus":"Help"}' };
    if (path === '/api/runs/7/diffs')
      return { text: body.summary ? 'M\tsrc/help.ts' : '+opener.focus()' };
  });
  assert.match(document.body.textContent, /Selected group · dialog/);
  const section = button('result · data').closest('section');
  assert.match(section.textContent, /2. repairui\/repairpassed/);
  assert.match(section.textContent, /No remaining concerns/);
  const prior = [...section.querySelectorAll('details')].find(
    (el) => el.querySelector('summary').textContent === 'Previous attempts (1)',
  );
  assert.equal(prior.open, false);
  assert.match(prior.textContent, /rejected/);
  assert.match(prior.textContent, /Missing focus/);
  assert.equal(prior.querySelector('details').open, true);
  await click('result · data');
  await until(() => dialog()?.querySelector('pre'));
  assert.equal(dialog().querySelector('pre').textContent, '{"focus":"Help"}');
  await click('Close');
  await click('Group files');
  await until(() => dialog()?.querySelector('pre'));
  assert.equal(dialog().querySelector('pre').textContent, 'M\tsrc/help.ts');
  await click('Close');
  await click('Stage diff');
  await until(() => dialog()?.querySelector('pre'));
  assert.equal(dialog().querySelector('pre').textContent, '+opener.focus()');
  assert.deepEqual(calls, [
    list,
    detail,
    page(22),
    ['POST', '/api/runs/7/diffs', { run: 7, assignment: 'dialog-7', summary: true, offset: 0 }],
    ['POST', '/api/runs/7/diffs', { run: 7, stage: 1, summary: false, offset: 0 }],
  ]);
});

test('a custom owner approval requires every page of every input and binds consent to the reviewed digest', async (t) => {
  const fixture = reviewRun();
  const { group, brief, run } = fixture;
  const digest = '9'.repeat(64);
  const task = {
    ...brief.task,
    id: 'ui/consent',
    description: 'Approve the keyboard plan.',
    outputs: {
      consent: {
        type: 'data',
        description: 'Owner decision',
        schema: { type: 'object', required: ['digest'] },
        verify: ['approval'],
      },
    },
  };
  Object.assign(group, {
    status: 'ready',
    agent: null,
    worktree: null,
    tasks: [{ position: 1, task: task.id, alias: 'consent', attempts: [] }],
  });
  fixture.stage.assignments = [group, fixture.coordinator];
  fixture.stage.consolidation = 'combine';
  Object.assign(brief, {
    task,
    position: 1,
    approval: null,
    worktree: null,
    inputs: {
      'proposal.lead.summary.handoff': {
        id: 32,
        name: 'handoff',
        kind: 'data',
        object: '6'.repeat(64),
        size: 25,
      },
      'proposal.ui.focus.plan': {
        id: 31,
        name: 'plan',
        kind: 'data',
        object: '5'.repeat(64),
        size: 18,
      },
    },
  });
  const { calls, changed } = await mount(t, fixture, (path, body) => {
    if (path === '/api/outputs/31/pages')
      return body.offset ? { text: 'Help"}' } : { text: '{"text":"é ', next: 12 };
    if (path === '/api/outputs/32/pages') return { text: '{"text":"Preserve focus"}' };
    if (path === '/api/assignments/dialog-7/approvals') {
      group.status = 'complete';
      group.tasks[0].attempts.push({
        id: 15,
        at: run.started_at + 600,
        verdict: 'passed',
        verification: { checks: [{ check: 'approval' }] },
        outputs: [{ id: 33, name: 'consent', kind: 'data', object: '8'.repeat(64), size: 77 }],
      });
      return run;
    }
  });
  await until(() => document.body.textContent.includes('Approval is unavailable'));
  assert.ok(!button('Agent instructions'));
  assert.ok(!button('Review proposal'));
  brief.approval = digest;
  // A prior claim or blocker cannot turn an owner decision into agent work.
  for (const status of ['ready', 'active', 'blocked']) {
    group.status = status;
    group.agent = status === 'ready' ? null : 'reader';
    await click('Refresh status');
    await until(() => button('Review proposal'));
    assert.match(document.body.textContent, /Only the owner can approve/);
    assert.ok(!button('Agent instructions'));
    assert.ok(!button('Review and apply'));
    assert.ok(!button('Approve exact proposal'));
  }
  const reads = Array(4).fill([list, detail, briefRead]).flat();
  assert.deepEqual(calls, reads);
  await click('Review proposal');
  const approve = () => button('Approve exact proposal');
  await until(() => button('Next page'));
  assert.ok(dialog().textContent.includes(digest));
  assert.match(dialog().textContent, /Output 1 of 2 · #31/);
  assert.ok(approve().disabled);
  await click('Next page');
  await until(() => button('Next output'));
  assert.match(dialog().textContent, /Byte offset 12/);
  assert.ok(approve().disabled);
  await click('Next output');
  await until(() => !approve().disabled);
  assert.match(dialog().textContent, /Output 2 of 2 · #32/);
  assert.equal(dialog().querySelector('pre').textContent, 'Preserve focus');
  await click('Previous');
  await until(() => button('Next output'));
  assert.ok(approve().disabled);
  await click('Next output');
  await until(() => !approve().disabled);
  await click(approve());
  await until(() => button('consent · data'));
  assert.ok(!button('Review proposal'));
  assert.equal(changed.mock.callCount(), 1);
  assert.deepEqual(calls, [
    ...reads,
    page(31),
    page(31, 12),
    page(32),
    page(31, 12),
    page(32),
    ['POST', '/api/assignments/dialog-7/approvals', { assignment: 'dialog-7', digest }],
    list,
    detail,
  ]);
});

test('applying requires the full patch and a current final snapshot, with no silent retry after a conflict', async (t) => {
  const fixture = reviewRun();
  finishGroup(fixture);
  const { run, stage, coordinator, brief } = fixture;
  Object.assign(coordinator, { status: 'active', selected: 'dialog', agent: 'lead' });
  Object.assign(brief, {
    assignment: coordinator.id,
    position: 1,
    task: { ...brief.task, id: 'evaluate/consolidation' },
    objective: coordinator.objective,
    coordination: {
      strategy: 'compare',
      selected: 'dialog',
      groups: { dialog: fixture.group.id, button: fixture.other.id },
      omitted: { 'dialog.repair.report': 'No remaining concerns.' },
    },
  });
  const snapshot = fixture.group.snapshot;
  const { calls, changed } = await mount(t, fixture, (path, body) => {
    if (path === '/api/runs/7/diffs')
      return body.offset ? { text: '+opener.focus()' } : { text: '-blur()\n', next: 8 };
    if (path === '/api/runs/7/applications') {
      if (body.snapshot === snapshot)
        return Response.json({ kind: 'aborted', message: 'Snapshot changed' }, { status: 409 });
      run.status = 'applied';
      return run;
    }
  });
  await until(() => button('Agent instructions'));
  assert.ok(!button('Review and apply'));
  await click('Agent instructions');
  const [harness, delegate] = dialog().querySelectorAll('pre');
  assert.match(harness.textContent, /Keep the selected group "dialog"/);
  assert.match(dialog().textContent, /Omitted · dialog.repair.report — No remaining concerns/);
  assert.match(delegate.textContent, /^Call workflow_brief with no arguments/);
  assert.match(delegate.textContent, /coordination\.selected.*coordination\.omitted/);
  assert.match(
    delegate.textContent,
    /workflow_diff.*run.*assignment.*group ID.*coordination\.groups/,
  );
  assert.match(delegate.textContent, /workflow_consolidate/);
  assert.doesNotMatch(delegate.textContent, /workflow_claim|decision-7|dialog-7|button-7/);
  await click('Close');
  finishStage(fixture);
  await click('Refresh status');
  await until(() => button('Review and apply'));
  assert.equal(
    document.querySelector('a[href="#/workflows/dialogs"]').textContent,
    'Current definition',
  );
  assert.ok(!button('Agent instructions'));
  assert.ok(!button('Review proposal'));
  assert.ok(button('Cancel run'));
  async function review() {
    await click('Review and apply');
    await until(() => button('Next page'));
    assert.ok(dialog().textContent.includes(stage.snapshot));
    assert.ok(button('Apply unstaged').disabled);
    await click('Next page');
    await until(() => !button('Apply unstaged').disabled);
    assert.equal(dialog().querySelector('pre').textContent, '+opener.focus()');
    await click('Apply unstaged');
  }
  await review();
  assert.match(dialog().textContent, /Snapshot changed/);
  assert.ok(button('Apply unstaged').disabled);
  assert.equal(changed.mock.callCount(), 0);
  await click('Close');
  stage.snapshot = '5'.repeat(40);
  await click('Refresh status');
  await until(() => button('Review and apply'));
  await review();
  await until(() => document.body.textContent.includes('Changes were applied'));
  assert.ok(!button('Review and apply'));
  assert.ok(!button('Cancel run'));
  assert.ok(!button('Agent instructions'));
  assert.ok(button('Stage diff'));
  assert.equal(changed.mock.callCount(), 1);
  const apply = (snapshot) => [
    ['POST', '/api/runs/7/diffs', { run: 7, summary: false, offset: 0 }],
    ['POST', '/api/runs/7/diffs', { run: 7, summary: false, offset: 8 }],
    ['POST', '/api/runs/7/applications', { run: 7, snapshot }],
  ];
  assert.deepEqual(calls, [
    list,
    detail,
    ['GET', '/api/assignments/decision-7/brief', null],
    list,
    detail,
    ...apply(snapshot),
    list,
    detail,
    ...apply(stage.snapshot),
    list,
    detail,
  ]);
});
