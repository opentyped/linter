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
  assert.match(entries()[0].textContent, /Dialogsactive.*0\/1 stage/);
  assert.doesNotMatch(entries()[0].textContent, /#7|full/);
  assert.match(entries()[0].title, /#7 · full · Repair/);
  const search = (text) => change(field('Find a run'), text);
  await search(' full ');
  assert.equal(entries().length, 2);
  await search('  sEtTings ');
  assert.equal(entries().length, 1);
  assert.equal(entries()[0].getAttribute('aria-current'), 'false');
  assert.match(entries()[0].textContent, /Dialogsreview.*1\/1 stage/);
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

test('reclaim moves a resolved pause into history and keeps a rejection actionable', async (t) => {
  const resumed = reviewRun();
  const rejected = reviewRun(6);
  for (const fixture of [resumed, rejected]) {
    const { group, run } = fixture;
    group.tasks[1].attempts.push({
      id: 12,
      at: run.started_at + 1,
      verdict: 'blocked',
      verification: { reason: 'Missing database' },
      outputs: [],
    });
  }
  rejected.group.tasks[1].attempts.push({
    id: 13,
    at: rejected.run.started_at + 2,
    verdict: 'rejected',
    verification: { reason: 'No focus assertion' },
    outputs: [],
  });
  await mount(t, resumed, undefined, [rejected]);
  await until(() => button('Agent instructions'));
  assert.equal(document.querySelector('[data-live=true] [role=alert]')?.textContent, undefined);
  assert.doesNotMatch(document.body.textContent, /Missing database/);
  await click('Tasks and results');
  const past = [...document.querySelectorAll('summary')].find(
    (item) => item.textContent === 'Previous attempts (1)',
  );
  assert.ok(past);
  assert.match(past.closest('details').textContent, /Missing database/);
  await click(entries()[1]);
  await until(() => document.querySelector('[data-live=true] [role=alert]'));
  const alert = document.querySelector('[data-live=true] [role=alert]');
  assert.match(alert.textContent, /Last attempt rejected.*No focus assertion/);
  assert.doesNotMatch(alert.textContent, /Missing database/);
});

test('long runs open on the current task and keep the blocker above collapsed history', async (t) => {
  const fixture = reviewRun();
  const { run, stage, group } = fixture;
  run.name = 'private_functions';
  run.request = 'Review this package. '.repeat(16) + 'Keep the API intact.';
  stage.position = 7;
  stage.title = 'Move the approved operations';
  group.status = 'blocked';
  group.tasks[1].title = 'Cover untested user outcomes';
  group.tasks[1].attempts.push({
    id: 12,
    at: run.started_at + 1,
    verdict: 'blocked',
    verification: { reason: 'Missing database' },
    outputs: [],
  });
  run.stages = Array.from({ length: 8 }, (_, index) =>
    index === 6
      ? stage
      : {
          position: index + 1,
          name: 'stage_' + index,
          status: index < 6 ? 'complete' : 'queued',
          assignments: [],
          consolidation: 'combine',
        },
  );
  const { calls } = await mount(t, fixture);
  await until(() => button('Agent instructions'));
  assert.equal(document.querySelector('h2').textContent, 'Private functions');
  const progress = document.querySelector('progress[aria-label="Completed stages"]');
  assert.equal(progress.value, 6);
  assert.equal(progress.max, 8);
  const live = document.querySelector('[data-live=true]');
  assert.match(live.textContent, /Task 2 of 2.*Cover untested user outcomes/);
  assert.match(live.querySelector('[role=alert]').textContent, /Missing database/);
  assert.ok(!live.textContent.includes(group.worktree));
  assert.equal(button('Tasks and results').getAttribute('aria-expanded'), 'false');
  const other = [...document.querySelectorAll('summary')].find(
    (item) => item.textContent === 'Other stages (7)',
  );
  assert.equal(other.closest('details').open, false);
  assert.equal(other.closest('details').querySelectorAll('details').length, 7);
  const details = document.getElementById(button('Run details').getAttribute('aria-controls'));
  assert.equal(details.hidden, true);
  await click('Run details');
  assert.equal(details.hidden, false);
  assert.ok(details.textContent.includes(run.baseline));
  assert.match(details.textContent, /Run #7 · full/);
  await click('Run details');
  await click('Full request');
  assert.ok(button('Show less').parentElement.textContent.includes(run.request));
  await click('Show less');
  assert.doesNotMatch(button('Full request').parentElement.textContent, /Keep the API intact/);
  await click('Tasks and results');
  assert.equal(button('Tasks and results').getAttribute('aria-expanded'), 'true');
  assert.ok(document.body.textContent.includes(group.worktree));
  assert.deepEqual(calls, [list, detail, briefRead]);
});

test('one group expands into a single ordered list without repeated labels or a waiting reviewer', async (t) => {
  const fixture = reviewRun();
  const { stage, group, coordinator } = fixture;
  group.name = 'increment';
  stage.assignments = [group, coordinator];
  stage.consolidation = 'combine';
  stage.title = 'Move the approved operations';
  group.tasks[1].title = 'Cover untested user outcomes';
  group.tasks.push({
    position: 3,
    task: 'change/implementation',
    alias: 'change/implementation',
    title: 'Implement the change',
    attempts: [],
  });
  const { calls } = await mount(t, fixture);
  await until(() => button('Agent instructions'));
  const stageCard = document.querySelector('[data-live=true]').closest('details');
  assert.match(stageCard.textContent, /Task 2 of 3/);
  assert.doesNotMatch(
    stageCard.textContent,
    /Increment|Coordinator|Lead review|Implement the change/,
  );
  await click('Tasks and results');
  assert.deepEqual(
    [...stageCard.querySelectorAll('section[data-step]')].map((row) => row.dataset.step),
    ['passed', 'current', 'pending'],
  );
  assert.equal(stageCard.textContent.match(/Cover untested user outcomes/g).length, 1);
  assert.match(stageCard.textContent, /Implement the change/);
  assert.doesNotMatch(stageCard.textContent, /Coordinator|Lead review|pending/i);
  assert.equal(
    stageCard.querySelector('section[aria-current="step"] strong').textContent,
    'Cover untested user outcomes',
  );
  await click('Tasks and results');
  assert.deepEqual(calls, [list, detail, briefRead]);
});

test('run details let the owner back out before cancelling the run', async (t) => {
  const fixture = reviewRun();
  const { run, stage } = fixture;
  const { calls, changed } = await mount(t, fixture, (path, _, method) => {
    if (path === '/api/runs/7' && method === 'DELETE') {
      run.status = 'cancelled';
      stage.status = 'cancelled';
      return run;
    }
  });
  await until(() => button('Agent instructions'));
  assert.ok(button('Cancel run').closest('[hidden]'));
  await click('Run details');
  await click('Cancel run');
  assert.ok(button('Confirm cancellation'));
  await click('Keep run');
  await until(() => !dialog());
  assert.equal(changed.mock.callCount(), 0);
  assert.deepEqual(calls, [list, detail, briefRead]);
  await click('Cancel run');
  await click('Confirm cancellation');
  await until(() => !button('Cancel run') && document.querySelector('[data-state=cancelled]'));
  assert.ok(!button('Agent instructions'));
  assert.equal(changed.mock.callCount(), 1);
  assert.deepEqual(
    calls.filter(([method]) => method === 'DELETE'),
    [['DELETE', '/api/runs/7', null]],
  );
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

test('agent, stage and run views render and copy the same Markdown and suppress stale instructions', async (t) => {
  const fixture = reviewRun();
  const { brief, group } = fixture;
  const instructions = '/api/assignments/dialog-7/instructions';
  const markdown = [
    '# Repair the dialog',
    '## Steps',
    '1. **Restore focus**.\n2. Test Escape.',
    '## Outputs',
    '- `fixes` (patch)',
    '## Output format',
    '```text\nresult: object\n## Skills\n```',
    '## Skills',
    '### Check the outcome\n\nVerify focus.\n\n## Example check\n\nUse the keyboard.',
    '',
  ].join('\n\n');
  const { calls } = await mount(t, fixture, (path) => {
    if (path === instructions) return { position: brief.position, task: brief.task.id, markdown };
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
  assert.ok(document.querySelector('summary[title*="2 parallel groups · compare"]'));
  assert.equal(document.querySelectorAll('[data-live=true]').length, 1);
  assert.ok(!button('Review and apply'));
  const copy = t.mock.method(navigator.clipboard, 'writeText', async () => {});
  for (const action of ['Agent instructions', 'Stage instructions', 'Instructions']) {
    await click(action);
    await until(() => dialog()?.querySelector('h1')?.textContent === 'Repair the dialog');
    assert.equal(dialog().querySelector('ol strong').textContent, 'Restore focus');
    const format = dialog().querySelector('pre');
    assert.equal(format.closest('details'), null);
    assert.deepEqual(
      [...dialog().querySelectorAll('[role=region] h2')].map((h) => h.textContent),
      ['Steps', 'Outputs', 'Output format', 'Skills', 'Example check'],
    );
    assert.equal(dialog().querySelector('h3').closest('details'), null);
    assert.match(format.textContent, /result: object\n## Skills/);
    assert.equal(dialog().querySelectorAll('h1').length, 1);
    assert.ok(!dialog().textContent.includes(brief.request));
    assert.ok(!dialog().textContent.includes('additionalProperties'));
    await click('Copy Markdown');
    assert.equal(copy.mock.calls.at(-1).arguments[0], markdown);
    await click('Markdown');
    assert.equal(dialog().querySelector('[role=region] > pre').textContent, markdown);
    if (action === 'Agent instructions') {
      const setup = button('Copy trusted harness instructions').closest('details');
      assert.equal(setup.open, false);
      await click(setup.querySelector('summary'));
      await click('Copy trusted harness instructions');
      const harness = copy.mock.calls.at(-1).arguments[0];
      assert.match(harness, /workflow_claim.*"dialog-7".*same agent "reader"/);
      assert.match(harness, /mcp -C \/project --assignment dialog-7/);
      assert.ok(!harness.includes(brief.task.instructions));
      assert.ok(!harness.includes(brief.request));
    }
    await click('Close');
  }
  brief.position = 1;
  await click('Refresh status');
  await until(() => document.body.textContent.includes('Assignment changed'));
  assert.ok(!button('Agent instructions'));
  assert.deepEqual(calls, [
    list,
    detail,
    briefRead,
    ['GET', instructions, null],
    ['GET', '/api/runs/7/previews/repair', null],
    ['GET', instructions, null],
    ['GET', '/api/runs/7/previews/repair', null],
    ['GET', instructions, null],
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

test('completed tasks show the actual claimed Markdown, even with no live assignment', async (t) => {
  const fixture = reviewed();
  const { group, brief } = fixture;
  const markdown =
    '# Repair the dialog\n\nUse the assigned checkout only.\n\n## Inputs\nRead result #28.';
  const { calls } = await mount(t, fixture, (path) => {
    if (path === '/api/runs/7/previews/repair')
      return {
        scope: 'Saved definition',
        assignments: [{ group: group.name, position: 2, task: brief.task, lessons: [], markdown }],
      };
  });
  const copy = t.mock.method(navigator.clipboard, 'writeText', async () => {});
  await click('Instructions');
  await until(() => dialog()?.querySelector('h1')?.textContent === 'Repair the dialog');
  assert.match(dialog().textContent, /Use the assigned checkout only.*Read result #28/s);
  assert.doesNotMatch(dialog().textContent, /Saved definition|Task preview/);
  await click('Copy Markdown');
  assert.equal(copy.mock.calls.at(-1).arguments[0], markdown);
  assert.ok(calls.every(([, path]) => !path.startsWith('/api/assignments/')));
});

test('browse many inputs using one picker and load only the chosen output', async (t) => {
  const fixture = reviewRun();
  const values = Array.from({ length: 30 }, (_, index) => [
    'review.group.task.step_' + index,
    {
      id: index + 100,
      name: 'step_' + index,
      kind: 'data',
      object: 'c'.repeat(64),
      size: 11,
    },
  ]);
  fixture.brief.inputs = Object.fromEntries(values);
  const { calls } = await mount(t, fixture, (path) => {
    if (path === '/api/assignments/dialog-7/instructions')
      return { position: 2, task: 'ui/repair', markdown: '# Repair the dialog' };
    if (path === '/api/outputs/129/pages') return { text: '{"text":"Found it."}' };
  });
  await until(() => button('Agent instructions'));
  await click('Agent instructions');
  const input = () => document.querySelector('select[aria-label="Assignment input"]');
  await until(input);
  const disclosure = input().closest('details');
  assert.equal(disclosure.open, false);
  assert.equal(disclosure.querySelectorAll('button').length, 1);
  assert.equal(disclosure.querySelector('summary').textContent, 'Open inputs (30)');
  await click(disclosure.querySelector('summary'));
  await change(input(), '29', 'change');
  await click('Open input');
  await until(() => document.body.textContent.includes('Found it.'));
  assert.ok(document.body.textContent.includes('Review / Group / Task / Step 29'));
  assert.deepEqual(
    calls.filter(([, path]) => path.includes('/outputs/')),
    [page(129)],
  );
});

test('only complete text results render as Markdown and copy the original source', async (t) => {
  const fixture = reviewed();
  const [trace, repair] = fixture.group.tasks;
  const markdown =
    '## Focus\n\n- **Help**  \n  restored\n\n![icon](https://example.com/a)\n\n<script>bad()</script>\n';
  const first = '## Résumé\n';
  const second = '**Help**';
  const next = Buffer.byteLength(first);
  Object.assign(trace.attempts[0].outputs[0], { kind: 'text', size: Buffer.byteLength(markdown) });
  Object.assign(repair.attempts.at(-1).outputs[0], { kind: 'text', size: next + second.length });
  const { calls } = await mount(t, fixture, (path, body) => {
    if (path === '/api/outputs/21/pages') return { text: markdown };
    if (path === '/api/outputs/22/pages')
      return body.offset ? { text: second } : { text: first, next };
  });
  await click('Tasks and results');
  await click('Trace');
  await until(() => dialog()?.querySelector('li strong'));
  assert.equal(dialog().querySelector('li strong').textContent, 'Help');
  assert.equal(dialog().querySelector('script, img'), null);
  await click('Copy Markdown');
  assert.equal(await navigator.clipboard.readText(), markdown);
  await click('Markdown');
  assert.equal(dialog().querySelector('pre').textContent, markdown);
  await click('Close');
  await click('Result');
  await until(() => button('Next page'));
  assert.equal(dialog().querySelector('pre').textContent, first);
  await click('Next page');
  await until(() => dialog()?.querySelector('pre')?.textContent === second);
  assert.deepEqual(calls, [list, detail, page(21), page(22), page(22, next)]);
});

test('inspect prior rejection, accepted evidence and the exact group and stage snapshots', async (t) => {
  const { calls } = await mount(t, reviewed(), (path, body) => {
    if (path === '/api/outputs/22/pages') return { text: '{"focus":"Help"}' };
    if (path === '/api/runs/7/diffs')
      return { text: body.summary ? 'M\tsrc/help.ts' : '+opener.focus()' };
  });
  assert.ok(button('Handoff'));
  assert.ok(!button('Result'));
  await click('Tasks and results');
  assert.match(document.body.textContent, /Selected group · dialog/);
  const section = button('Result').closest('section');
  assert.match(section.textContent, /Repair/);
  assert.equal(section.dataset.step, 'passed');
  assert.ok(section.querySelector('[aria-label="passed"]'));
  assert.ok(section.querySelector('strong[title*="ui/repair"]'));
  assert.ok(!section.querySelector('pre'));
  assert.match(section.textContent, /No remaining concerns/);
  const prior = [...section.querySelectorAll('details')].find(
    (el) => el.querySelector('summary').textContent === 'Previous attempts (1)',
  );
  assert.equal(prior.open, false);
  assert.match(prior.textContent, /rejected/);
  assert.match(prior.textContent, /Missing focus/);
  assert.equal(prior.querySelector('details').open, true);
  await click('Result');
  await until(() => dialog()?.querySelector('pre'));
  assert.equal(dialog().querySelector('pre').textContent, '{"focus":"Help"}');
  await click('Close');
  await click('Group diff');
  await until(() => dialog()?.querySelector('pre'));
  await click('Files');
  await until(() => dialog()?.querySelector('pre')?.textContent === 'M\tsrc/help.ts');
  assert.equal(dialog().querySelector('pre').textContent, 'M\tsrc/help.ts');
  await click('Close');
  await click('Stage diff');
  await until(() => dialog()?.querySelector('pre'));
  assert.equal(dialog().querySelector('pre').textContent, '+opener.focus()');
  assert.deepEqual(calls, [
    list,
    detail,
    page(22),
    ['POST', '/api/runs/7/diffs', { run: 7, assignment: 'dialog-7', summary: false, offset: 0 }],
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
  await until(() => !button('Review proposal') && button('Tasks and results'));
  await click('Tasks and results');
  await until(() => button('Consent'));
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
    if (path === '/api/assignments/' + coordinator.id + '/instructions')
      return {
        position: 1,
        task: brief.task.id,
        markdown:
          '# Review the groups\n\n- Omitted `dialog.repair.report` — No remaining concerns.\n\nReview with `workflow_diff`, then use `workflow_consolidate`.',
      };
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
  await until(() => dialog()?.querySelector('h1'));
  const harness = button('Copy trusted harness instructions')
    .closest('details')
    .querySelector('pre');
  assert.match(harness.textContent, /Keep the selected group "dialog"/);
  assert.match(harness.textContent, /main session/);
  assert.doesNotMatch(harness.textContent, /fresh MCP session/);
  assert.match(dialog().textContent, /Omitted dialog.repair.report — No remaining concerns/);
  assert.match(dialog().textContent, /workflow_diff.*workflow_consolidate/);
  await click('Close');
  finishStage(fixture);
  await click('Refresh status');
  await until(() => button('Review and apply'));
  await click('Run details');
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
    ['GET', '/api/assignments/decision-7/instructions', null],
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
