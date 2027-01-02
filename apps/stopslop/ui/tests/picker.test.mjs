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
  select,
  setup,
  studio,
  summary,
  until,
} from './studio.mjs';

const renderComponent = await setup();
const vite = await studio();
const { Actions } = await vite.ssrLoadModule('/src/pages/tools/_components/actions/index.tsx');

async function mount(t, action, result, fixture = reviewRun()) {
  const { run, brief } = fixture;
  const latest = reviewRun(9).run;
  const rows = [summary(latest), summary(run)];
  const tool = { name: 'workflow_' + action, description: 'Workflow test', inputSchema: {} };
  const path = '/api/tools/' + tool.name;
  const calls = api(t, async (url, body) => {
    if (url === '/api/runs') return rows.map((row) => summary(row.id === run.id ? run : latest));
    if (url === '/api/runs/7') return run;
    if (url === '/api/runs/9') return latest;
    if (url === '/api/assignments/' + brief.assignment + '/brief') return brief;
    if (url === path) {
      const value = await result(body);
      return value instanceof Response ? value : { result: JSON.stringify(value) };
    }
  });
  const render = renderComponent(t, Actions);
  await render({ tool, onProjectChange: t.mock.fn() });
  await until(() =>
    action === 'output' ? button('Read output') : document.querySelector('[role=combobox]'),
  );
  return { calls, rows, ...fixture };
}

const list = ['GET', '/api/runs', null];
const detail = ['GET', '/api/runs/7', null];
const read = ['GET', '/api/assignments/dialog-7/brief', null];
const post = (name, args) => ['POST', '/api/tools/workflow_' + name, args];
const instruction = 'Use the assigned checkout.\n\n- Call `workflow_submit` when done.';
const showsInstruction = () =>
  [...document.querySelectorAll('li code')].some((node) => node.textContent === 'workflow_submit');
const fill = (name, value) => change(field(name), value);
const check = (name) =>
  click(
    [...document.querySelectorAll('label')]
      .find((label) => label.textContent === name)
      ?.querySelector('input'),
  );
async function choose(id = 'dialog-7') {
  await select('Run', 7);
  await assignment(id);
}

async function assignment(id) {
  await until(() => document.querySelectorAll('[role=combobox]').length === 2);
  await select('Assignment', id);
  await until(
    () =>
      button('Submit outputs') ||
      button('Read brief') ||
      button('Claim assignment') ||
      button('Consolidate stage') ||
      document.body.textContent.includes('Assignment changed'),
  );
}

test('a missing selection cannot submit Latest until it is explicitly chosen', async (t) => {
  const { calls, rows } = await mount(t, 'status', () => reviewRun(9).run);
  await select('Run', 7);
  rows.pop();
  await click('Refresh');
  await until(() => /#7.*unavailable/i.test(document.body.textContent));
  assert.ok(button('View status').disabled);
  assert.deepEqual(calls, [list, list]);
  await select('Run', '');
  await click('View status');
  assert.match(document.body.textContent, /Open run #9/);
  assert.deepEqual(calls, [list, list, post('status', {})]);
});

test('status shows stage progress and accepted evidence until the run changes', async (t) => {
  const { calls } = await mount(t, 'status', () => reviewRun().run);
  await select('Run', 7);
  await click('View status');
  assert.match(document.body.textContent, /Open run #7 · dialogs/);
  assert.match(document.body.textContent, /0\/1 stages complete/);
  assert.match(document.body.textContent, /opener · passed/);
  assert.match(document.body.textContent, /edit · patch · Output #20/);
  assert.match(document.body.textContent, /repair · pending/);
  await select('Run', 9);
  assert.doesNotMatch(document.body.textContent, /Open run #7|Output #20/);
  assert.deepEqual(calls, [list, post('status', { run: 7 })]);
});

test('Read output renders complete Markdown and keeps fragments and untyped JSON literal', async (t) => {
  const text = '# Résumé\n\n**Help** has focus.\n';
  const next = Buffer.byteLength(text);
  const record = '{"note":"**Help** has focus."}';
  const { calls } = await mount(t, 'output', ({ output, offset }) => {
    if (output === 21) return { kind: 'text', text, next: null };
    if (output === 23) return { kind: null, text: record, next: null };
    if (output === 24) return { text: record, next: null };
    return offset ? { kind: 'text', text: '## More' } : { kind: 'text', text, next };
  });
  await fill('Output ID', '21');
  await click('Read output');
  await until(() => document.querySelector('h1')?.textContent === 'Résumé');
  await click('Copy Markdown');
  assert.equal(await navigator.clipboard.readText(), text);
  await click('Markdown');
  assert.equal(document.querySelector('[aria-label="Task output"] > pre').textContent, text);
  await fill('Output ID', '22');
  await click('Read output');
  assert.ok(!button('Copy Markdown'));
  assert.equal(document.querySelector('pre').textContent, text);
  await click('Next page · Byte ' + next);
  assert.ok(!button('Copy Markdown'));
  assert.equal(document.querySelector('pre').textContent, '## More');
  for (const id of ['23', '24']) {
    await fill('Output ID', id);
    await click('Read output');
    assert.equal(document.querySelector('pre').textContent, record);
    assert.ok(!button('Copy Markdown'));
  }
  assert.deepEqual(calls, [
    post('output', { output: 21 }),
    post('output', { output: 22 }),
    post('output', { output: 22, offset: next }),
    post('output', { output: 23 }),
    post('output', { output: 24 }),
  ]);
});

test('restoring an active run reloads the assignment and refuses a brief for a different occurrence', async (t) => {
  const { calls, rows, brief } = await mount(t, 'submit');
  brief.instruction = instruction;
  await choose();
  await until(showsInstruction);
  assert.ok(button('Submit outputs'));
  const row = rows.pop();
  await click('Refresh');
  await until(() => /#7.*unavailable/i.test(document.body.textContent));
  assert.ok(!button('Submit outputs'));
  rows.push(row);
  brief.position = 1;
  await click('Refresh');
  assert.ok(!button('Submit outputs'));
  await assignment('dialog-7');
  assert.match(document.body.textContent, /Assignment changed/);
  assert.ok(!button('Submit outputs'));
  brief.position = 2;
  await click('Refresh');
  await assignment('dialog-7');
  assert.ok(button('Submit outputs'));
  assert.deepEqual(calls, [list, detail, read, list, list, detail, read, list, detail, read]);
});

test('read a group brief with its worked example, frozen inputs and scoped checkout link', async (t) => {
  const { calls, brief } = await mount(t, 'brief', () => brief);
  brief.instruction = instruction;
  brief.task.outputs.summary = { type: 'text', description: 'What changed' };
  await select('Run', 7);
  await until(() => button('Read brief'));
  assert.ok(button('Read brief').disabled);
  await assignment('dialog-7');
  await click('Read brief');
  await until(() => document.body.textContent.includes('Worked example'));
  await until(showsInstruction);
  assert.match(document.body.textContent, /Focus returns to Help/);
  assert.match(document.body.textContent, /repair.dialog.before.trace · Output #21 · 28 bytes/);
  assert.match(document.body.textContent, /Scope · src\/\*\*/);
  assert.match(document.body.textContent, /Dialog changes/);
  assert.match(document.body.textContent, /summary \(Markdown\) — What changed/);
  assert.match(document.body.textContent, /result · JSON schema/);
  assert.doesNotMatch(document.body.textContent, /summary · JSON schema/);
  assert.equal(
    document.querySelector('a[href*="code_search"]').getAttribute('href'),
    '#/tools/code_search?assignment=dialog-7',
  );
  assert.deepEqual(calls, [list, detail, post('brief', { assignment: 'dialog-7' })]);
});

test('a failed verification keeps the draft guarded until a corrected submission advances the group', async (t) => {
  const omitted = { report: 'No remaining concerns.' };
  const fixture = reviewRun();
  const summary = '    opener.focus()\n\n**Help** has focus.  \nEscape closes the dialog.\n';
  fixture.brief.task.outputs.summary = { type: 'text', description: 'What changed' };
  const { calls, group } = await mount(
    t,
    'submit',
    ({ outputs }) => {
      if (!outputs.result.focus) {
        const reason = 'output result does not satisfy /required';
        fixture.group.tasks[1].attempts.push({
          id: 12,
          at: fixture.run.started_at + 200,
          verdict: 'rejected',
          verification: { reason },
          outputs: [],
        });
        return Response.json({ kind: 'invalid_argument', message: reason }, { status: 400 });
      }
      finishGroup(fixture);
      return fixture.run;
    },
    fixture,
  );
  await choose();
  assert.match(document.body.textContent, /Checks · scope, tests/);
  assert.match(document.body.textContent, /Git captures this patch/);
  assert.match(document.body.textContent, /report · review/);
  assert.match(document.body.textContent, /summary · Markdown/);
  assert.equal(field('summary').tagName, 'TEXTAREA');
  assert.equal(document.querySelectorAll('details pre').length, 1, 'only data needs a schema');
  await fill('summary', summary);
  await fill('result', '{');
  await fill('findings', '15, 18');
  await check('Omit report');
  assert.ok(button('Submit outputs').disabled);
  await fill('result', '{}');
  assert.ok(button('Submit outputs').disabled, 'omissions require a reason');
  await fill('Reason for omitting report', omitted.report);
  await fill('result', '{');
  assert.ok(button('Submit outputs').disabled, 'result must be JSON');
  await fill('findings', '15, 15');
  await fill('result', '{}');
  assert.ok(button('Submit outputs').disabled);
  await fill('findings', '15, 18');
  await fill('summary', ' \n\t\u0085');
  assert.ok(button('Submit outputs').disabled, 'Markdown must contain non-whitespace');
  await fill('summary', summary);
  assert.equal(button('Submit outputs').disabled, false);
  await click('Submit outputs');
  assert.match(document.body.textContent, /output result does not satisfy/);
  const confirm = t.mock.method(window, 'confirm', () => false);
  await click('Refresh');
  await select('Run', 9);
  assert.equal(confirm.mock.callCount(), 2);
  assert.equal(field('result').value, '{}');
  assert.equal(field('summary').value, summary);
  assert.equal(field('findings').value, '15, 18');
  assert.equal(field('Reason for omitting report').value, omitted.report);
  await fill('result', '{"focus":"Help"}');
  await fill('findings', '');
  assert.ok(button('Submit outputs').disabled, 'blank findings are missing');
  assert.match(document.body.textContent, /\[\] for no annotations/);
  await fill('findings', ' [] ');
  assert.equal(button('Submit outputs').disabled, false);
  await click('Submit outputs');
  await until(() => document.body.textContent.includes('No eligible assignment'));
  assert.match(document.body.textContent, /repair · passed/);
  assert.match(document.body.textContent, /result · data · Output #22/);
  assert.match(document.body.textContent, /coordinator · ready/);
  assert.ok(!button('Submit outputs'));
  for (const alert of document.querySelectorAll('[role=alert]'))
    assert.doesNotMatch(alert.textContent, /output result does not satisfy/);
  const history = JSON.parse(document.querySelector('details pre').textContent);
  assert.deepEqual(
    history.stages[0].assignments[0].tasks[1].attempts.map((a) => a.verdict),
    ['rejected', 'passed'],
  );
  const submit = (result, findings) =>
    post('submit', {
      assignment: group.id,
      position: 2,
      outputs: { result, findings, summary },
      omitted,
    });
  assert.deepEqual(calls, [
    list,
    detail,
    read,
    submit({}, [15, 18]),
    submit({ focus: 'Help' }, []),
    list,
    detail,
  ]);
  await select('Run', 9);
  assert.equal(confirm.mock.callCount(), 2);
  assert.doesNotMatch(document.body.textContent, /Output #22/);
});

test('reporting a blocker sends only its reason, without partial outputs or omissions', async (t) => {
  const reason = 'Missing test fixture for Help.';
  const { calls, group, run } = await mount(t, 'submit', () => {
    group.status = 'blocked';
    group.tasks[1].attempts.push({
      id: 12,
      at: run.started_at + 200,
      verdict: 'blocked',
      verification: { reason },
      outputs: [],
    });
    return run;
  });
  await choose();
  await fill('result', '{"focus":null}');
  await check('Omit report');
  await check('Report a blocker');
  assert.ok(button('Pause assignment').disabled);
  await fill('What is blocking this task?', 'é'.repeat(2049));
  assert.ok(button('Pause assignment').disabled);
  await fill('What is blocking this task?', reason);
  await click('Pause assignment');
  await until(() => document.body.textContent.includes('No eligible assignment'));
  assert.match(document.body.textContent, /dialog · blocked/);
  assert.ok(!button('Pause assignment'));
  assert.deepEqual(calls, [
    list,
    detail,
    read,
    post('submit', { assignment: group.id, position: 2, blocked: reason }),
    list,
    detail,
  ]);
});

test('inspect a group snapshot on an inactive run and follow server byte offsets without losing scope', async (t) => {
  const fixture = reviewRun();
  fixture.run.status = 'cancelled';
  const patch = '--- a/file.md\n+++ b/file.md\n@@ -1 +1 @@\n-# Old\n+# New\n';
  const { calls } = await mount(
    t,
    'diff',
    (args) => {
      if (!args.assignment) return { text: patch };
      return args.offset ? { text: 'src/help.ts' } : { text: 'M\té\n', next: 5 };
    },
    fixture,
  );
  await select('Run', 7);
  await until(() => button('Inspect changes'));
  await click('Inspect changes');
  assert.equal(document.querySelector('pre').textContent, patch);
  assert.ok(!button('Copy Markdown'));
  await select('Compare changes', '1');
  await check('Show only file names and status');
  await fill('Page size in bytes', '3');
  assert.ok(button('Inspect changes').disabled);
  await fill('Page size in bytes', '5');
  await click('Inspect changes');
  await click('Next page · Byte 5');
  assert.match(document.body.textContent, /Byte offset 5/);
  assert.match(document.body.textContent, /src\/help.ts/);
  const args = { run: 7, assignment: 'button-7', summary: true, limit: 5 };
  assert.deepEqual(calls, [
    list,
    detail,
    post('diff', { run: 7, summary: false }),
    post('diff', args),
    post('diff', { ...args, offset: 5 }),
  ]);
  await select('Compare changes', '');
  assert.doesNotMatch(document.body.textContent, /Byte offset 5|src\/help.ts/);
  assert.equal(field('Page size in bytes').value, '');
});

function comparison() {
  const fixture = reviewRun();
  finishGroup(fixture);
  const { coordinator, brief, run, group, other } = fixture;
  Object.assign(brief, {
    assignment: coordinator.id,
    position: 1,
    inputs: {
      ...brief.inputs,
      'repair.button.opener.edit': other.tasks[0].attempts[0].outputs[0],
      'repair.dialog.repair.result': group.tasks[1].attempts[0].outputs[0],
    },
    scope: [],
    worktree: null,
    objective: coordinator.objective,
    task: {
      ...brief.task,
      id: 'evaluate/consolidation',
      description: 'Verify the selected repair.',
      instructions: 'Review the competing changes and account for both.',
      outputs: {
        handoff: {
          type: 'data',
          description: 'Reconciled result',
          schema: { type: 'object', required: ['decision', 'action', 'next'] },
        },
      },
    },
    instruction: 'Review every alternative and settle the stage.',
  });
  return fixture;
}

test('claiming a comparison requires a new agent and an explicit choice of group', async (t) => {
  const fixture = comparison();
  const { coordinator, brief } = fixture;
  const { calls } = await mount(
    t,
    'claim',
    ({ agent, select }) => {
      Object.assign(coordinator, { agent, selected: select, status: 'active' });
      brief.worktree = '.stopslop/local/worktrees/' + coordinator.id;
      return brief;
    },
    fixture,
  );
  await choose(coordinator.id);
  await fill('Agent identity', 'reader');
  assert.match(document.body.textContent, /already owns another assignment/);
  assert.ok(button('Claim assignment').disabled);
  await fill('Agent identity', 'lead');
  assert.ok(button('Claim assignment').disabled);
  await select('Selected alternative', 'dialog');
  await click('Claim assignment');
  await until(() => document.querySelectorAll('[role=combobox]').length === 2);
  assert.match(document.body.textContent, /Verify the selected repair/);
  assert.match(document.body.textContent, /repair.button.opener.edit · Output #20/);
  assert.match(document.body.textContent, /repair.dialog.repair.result · Output #22/);
  assert.deepEqual(calls, [
    list,
    detail,
    ['GET', '/api/assignments/decision-7/brief', null],
    post('claim', { assignment: coordinator.id, agent: 'lead', select: 'dialog' }),
    list,
    detail,
  ]);
});

test('the comparison coordinator reviews both groups before publishing the chosen handoff', async (t) => {
  const fixture = comparison();
  const { coordinator, run } = fixture;
  Object.assign(coordinator, { status: 'active', selected: 'dialog', agent: 'lead' });
  const { calls } = await mount(
    t,
    'consolidate',
    () => {
      finishStage(fixture);
      return run;
    },
    fixture,
  );
  await choose(coordinator.id);
  assert.match(document.body.textContent, /Selected alternative · dialog/);
  const reviews = { dialog: 'Passes Tab and Escape.', button: 'Misses keyboard activation.' };
  const handoff = {
    decision: 'Use the dialog handler.',
    action: 'Verified both paths.',
    next: 'Owner reviews the patch.',
  };
  await fill('Review · dialog', reviews.dialog);
  await fill('Decision and rationale', handoff.decision);
  await fill('Work completed and verified', handoff.action);
  await fill('Next owner and input or final outcome', handoff.next);
  assert.ok(button('Consolidate stage').disabled);
  await fill('Review · button', reviews.button);
  await click('Consolidate stage');
  await until(() => document.body.textContent.includes('1/1 stages complete'));
  assert.match(document.body.textContent, /handoff · data · Output #25/);
  await until(() => document.querySelector('[role=combobox]'));
  assert.ok(!button('Consolidate stage'));
  assert.equal(document.querySelector('[role=combobox]').textContent, '#7 · dialogs · review');
  assert.match(document.body.textContent, /review · full/);
  assert.ok(
    [...document.querySelectorAll('a[href="#/workflows/runs/7"]')].some(
      (link) => link.textContent === 'Open run #7 · dialogs',
    ),
  );
  assert.doesNotMatch(document.body.textContent, /unavailable/i);
  await click('Refresh');
  await until(() => document.querySelector('[role=combobox]'));
  assert.equal(
    document.querySelector('a[href="#/workflows/runs/7"]').textContent,
    'Open run #7 for review',
  );
  assert.ok(!button('Consolidate stage'));
  assert.doesNotMatch(document.body.textContent, /unavailable/i);
  assert.deepEqual(calls, [
    list,
    detail,
    ['GET', '/api/assignments/decision-7/brief', null],
    post('consolidate', { assignment: coordinator.id, reviews, handoff }),
    list,
    list,
  ]);
});

test('inspect project paths in the claimed assignment without fetching the main checkout', async (t) => {
  const tool = {
    name: 'arch_check',
    description: 'Check project paths.',
    inputSchema: { properties: { paths: { type: 'array' }, assignment: { type: 'string' } } },
  };
  const calls = api(t, (path) =>
    path === '/api/tools/arch_check' ? { result: 'Checked the dialog handler.' } : undefined,
  );
  const changed = t.mock.fn();
  await renderComponent(t, Actions)({ tool, assignment: '713', onProjectChange: changed });
  await fill('Project paths', 'src/help.ts\n../unrelated');
  assert.match(document.body.textContent, /Path 2 · Use a repository-relative path/);
  assert.ok(button('Check project').disabled);
  await fill('Project paths', 'src/help.ts\n\n src/dialog.ts ');
  await click('Check project');
  assert.match(document.body.textContent, /Checked the dialog handler/);
  assert.deepEqual(calls, [
    [
      'POST',
      '/api/tools/arch_check',
      { paths: ['src/help.ts', 'src/dialog.ts'], assignment: '713' },
    ],
  ]);
  assert.equal(changed.mock.callCount(), 0);
});
