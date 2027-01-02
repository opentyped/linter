import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { act } from 'react';
import {
  bindings,
  api,
  button,
  change,
  click,
  field,
  select,
  setup,
  studio,
  until,
} from './studio.mjs';

const renderComponent = await setup();

const vite = await studio();
const { Studio } = await vite.ssrLoadModule('/src/_components/studio/index.tsx');

// Both bundled skills store the complete Markdown in a literal body block.
const skills = new URL('../../../../domain/workflows/workflow/skills/', import.meta.url);
const lessons = ['structure/packages', 'process/review'].map((id) => {
  const body = readFileSync(new URL(id + '.yml', skills), 'utf8')
    .replace(/^body: \|\r?\n/, '')
    .replace(/^  /gm, '');
  return { id, body };
});
const review = {
  id: 'evaluate/generality',
  title: 'Find reusable behavior',
  description: 'Find reusable behavior.',
  outputs: {
    callers: {
      type: 'data',
      description: 'Caller locations',
      schema: { type: 'array', items: { type: 'string' } },
    },
  },
  when: 'Reviewing a package.',
  instructions: 'Trace actual callers.',
  done: '- **Deliverable** A caller map.\n- **Check** Every caller has a file and line.',
  example:
    '- **Input** `src/line.ts` exports read.\n- **Action** Trace reads from the editor.\n- **Result** Only `src/editor.ts:24` calls read.',
  skills: lessons.map((lesson) => lesson.id),
};
const design = {
  id: 'design/extraction',
  title: 'Plan an extraction',
  description: 'Plan extraction.',
  outputs: { plan: { type: 'text', description: 'Destination' } },
  when: 'Candidates exist.',
  instructions: 'Compare destinations.',
  done: '- **Deliverable** A destination.\n- **Check** Justify the move.',
  example:
    '- **Input** `src/editor.ts` owns the only caller.\n- **Action** Compare usage.\n- **Result** Keep the helper local.',
  skills: [],
};
const coordinator = {
  ...design,
  id: bindings.lead_review,
  title: 'Review group results',
  description: 'Review all group results.',
  instructions: 'Account for each candidate and choose a destination.',
  outputs: {
    handoff: {
      type: 'data',
      description: 'Reconciled result',
      schema: { type: 'object', required: ['decision', 'action', 'next'] },
    },
  },
};
const evidence = {
  ...review,
  id: 'change/annotations',
  title: 'Record findings',
  outputs: { findings: { type: 'annotations', description: 'Locations to revisit' } },
};
const callers = {
  name: 'callers',
  objective: 'Find every caller.',
  context: 'project',
  tasks: [review.id],
  scope: ['src/**'],
};
const moves = {
  name: 'moves',
  objective: 'Check destinations independently.',
  context: 'project',
  tasks: [{ task: review.id, as: 'first' }, design.id, { task: review.id, as: 'second' }],
  publish: ['first.callers', 'design/extraction.plan', 'second.callers'],
};
const stages = [
  {
    name: 'scope',
    groups: [
      { name: 'moves', objective: 'Identify packages.', context: 'report', tasks: [design.id] },
    ],
  },
  {
    name: 'review',
    title: 'Compare approaches',
    consolidation: 'compare',
    groups: [callers, moves],
  },
  {
    name: 'evidence',
    groups: [{ name: 'record', objective: 'Record the findings.', tasks: [evidence.id] }],
  },
];
const workflow = { id: 'package-review', description: 'Review a directory.', stages };
const catalog = {
  bindings,
  workflows: [workflow],
  tasks: [review, design, coordinator, evidence],
  skills: lessons.map(({ id }) => ({ id, body: 'Old catalog text' })),
  origins: { 'workflow/package-review': 'project' },
};
const scope = workflow.description + ' · full';

const callerGuide =
  '## Outputs\n- `callers` (data) — Caller locations\n\n## Output format\n```text\ncallers: array\n  Item: string\n```';
const leadGuide =
  '## Outputs\n- `handoff` (data) — Reconciled result\n\n## Output format\n```text\nhandoff: object · required: decision, action, next\n```';

function preview(stage, tasks = catalog.tasks) {
  const assignments = stage.groups.flatMap((group) =>
    group.tasks.map((ref, i) => {
      const task = tasks.find((t) => t.id === (ref.task ?? ref));
      return {
        group: group.name,
        objective: group.objective,
        position: i + 1,
        task,
        output_guide: task.id === review.id ? callerGuide : undefined,
        lessons: task.skills.length ? lessons : [],
      };
    }),
  );
  if (stage.groups.length > 1) {
    assignments.push({
      group: 'coordinator',
      objective: 'Review the contributions and settle the stage.',
      position: 1,
      task: coordinator,
      output_guide: leadGuide,
      lessons: [],
    });
  }
  return { scope, assignments };
}

const find = (selector) => document.querySelector(selector);
const diagram = () => find('[aria-label="Workflow diagram"]');
const inspector = () => find('[aria-label="Stage editor"]');
const inEditor = (name) => click(button(name, inspector()));
const inDialog = (name) => click(button(name, find('dialog[open]')));
const tasks = () => [...document.querySelectorAll('dialog nav[aria-label="Stage tasks"] button')];
const selected = () => tasks().findIndex((b) => b.getAttribute('aria-pressed') === 'true');
const post = (workflow, stage = 'review', mode = 'full') => [
  'POST',
  '/api/workflow-previews',
  { workflow, stage, mode },
];

function control(label) {
  const matches = diagram().querySelectorAll(`button[aria-label="${label}"]`);
  assert.equal(matches.length, 1, label);
  return matches[0];
}

async function previewStage(name) {
  const stage = stages.find((stage) => stage.name === name);
  await click(control('Edit stage ' + name));
  assert.equal(field('Stage ID').value, name);
  assert.equal(field('Group name').value, stage.groups[0].name);
  await inEditor('Preview instructions');
}

async function mount(t, ...responses) {
  const requests = api(t, (path, body, method) => {
    if (path === '/api/catalog' && method === 'GET') return catalog;
    if (path === '/api/workflow-previews')
      return responses.shift() ?? preview(body.workflow.stages.find((s) => s.name === body.stage));
  });
  const render = renderComponent(t, Studio);
  await render({ views: ['workflow'] });
  await until(() => button('Edit stage review'));
  assert.deepEqual(requests.shift(), ['GET', '/api/catalog', null]);
  assert.deepEqual(requests, []);
  return requests;
}

test('direct previews distinguish groups with the same name across stages while editing', async (t) => {
  const requests = await mount(t);
  assert.equal(inspector(), null);
  assert.equal(button('Start run', diagram()), undefined);
  for (const stage of stages) await click(control('Outputs of ' + stage.name));
  assert.match(diagram().textContent, /Run result/);
  assert.match(diagram().textContent, /Markdown/);
  assert.equal(button('Preview lead review for scope'), undefined);
  assert.equal(button('Preview lead review for evidence'), undefined);
  assert.doesNotMatch(diagram().textContent, /separate reviewer|coordinator/i);
  for (const label of [
    'Add stage',
    'Edit stage scope',
    'Edit group moves in scope',
    'Preview Plan an extraction in moves of scope',
    'Edit stage review',
    'Edit group callers in review',
    'Preview Find reusable behavior in callers of review',
    'Edit group moves in review',
    'Preview first in moves of review',
    'Preview Plan an extraction in moves of review',
    'Preview second in moves of review',
    'Preview lead review for review',
    'Edit stage evidence',
    'Edit group record in evidence',
    'Preview Record findings in record of evidence',
  ]) {
    assert.equal(control(label).disabled, false, label);
  }

  await click(control('Preview second in moves of review'));
  await until(() => find('dialog h1'));
  assert.equal(selected(), 3);
  assert.equal(find('dialog h1').textContent, review.title);
  assert.match(find('dialog').textContent, /4 of 5 · Moves/);
  await inDialog('Close instructions');
  assert.equal(inspector(), null);

  await click(control('Edit group moves in review'));
  assert.equal(field('Objective').value, moves.objective);
  const objective = 'Check moves against the caller map.';
  await change(field('Objective'), objective);
  await inEditor('Close stage editor');
  assert.equal(inspector(), null);

  await click(control('Edit group moves in scope'));
  assert.equal(field('Objective').value, stages[0].groups[0].objective);
  await inEditor('Close stage editor');
  await click(control('Preview Plan an extraction in moves of review'));
  await until(() => find('dialog h1'));
  assert.equal(selected(), 2);
  assert.equal(find('dialog h1').textContent, design.title);
  assert.ok(find('dialog').textContent.includes(objective));
  await inDialog('Close instructions');
  await click(control('Edit group moves in review'));
  assert.equal(field('Objective').value, objective);
  assert.equal(button('Save workflow').disabled, false);
  const edited = { ...stages[1], groups: [callers, { ...moves, objective }] };
  const draft = { ...workflow, stages: stages.with(1, edited) };
  assert.deepEqual(requests, [post(workflow), post(draft)]);
});

test('Markdown and data work without a checkout while annotations still need project files', async (t) => {
  await mount(t);
  await click(control('Edit group moves in review'));
  await select('Context', 'blind');
  assert.equal(button('Save workflow').disabled, false);
  await inEditor('Close stage editor');
  await click(control('Edit group record in evidence'));
  await select('Context', 'report');
  assert.match(document.body.textContent, /change\/annotations needs project context/);
  assert.ok(button('Save workflow').disabled);
});

test('stage opens the first assignment with rendered lessons and copies its exact Markdown', async (t) => {
  const requests = await mount(t);
  await previewStage('review');
  await until(() => find('dialog ol li strong'));
  const dialog = find('dialog[open]');
  assert.equal(
    document.getElementById(dialog.getAttribute('aria-labelledby')).textContent,
    'Stage 2 · Compare approaches',
  );
  assert.equal(selected(), 0);
  assert.equal(find('dialog h1').textContent, review.title);
  assert.deepEqual(
    [...dialog.querySelectorAll('h3')].map((h) => h.textContent),
    review.skills,
  );
  const firstRule = /^1\. \*\*(.+?)\*\*/m.exec(lessons[0].body)[1];
  assert.equal(find('dialog ol li strong').textContent, firstRule);
  assert.match(dialog.textContent, /Worked example/);
  assert.match(dialog.textContent, /callers: array/);
  assert.match(dialog.textContent, /Only src\/editor\.ts:24 calls read/);
  await inDialog('Copy Markdown');
  assert.equal(find('dialog [role=status]').textContent, 'Copied');
  await inDialog('Markdown');
  assert.equal(find('dialog h1'), null);
  const raw = find('dialog pre').textContent;
  assert.ok(raw.startsWith('# ' + review.title) && raw.includes(review.id));
  assert.equal(await navigator.clipboard.readText(), raw);
  for (const text of [
    'Callers · Task 1',
    review.description,
    callers.objective,
    '## Outputs',
    callerGuide,
    scope,
    review.when,
    review.instructions,
    review.done,
    '## Worked example',
    review.example,
    ...lessons.map((lesson) => lesson.body),
  ])
    assert.ok(raw.includes(text), text);
  assert.ok(!raw.includes(design.instructions) && !raw.includes('Old catalog text'));
  assert.doesNotMatch(raw, /```json|"schema"/);
  await inDialog('Preview');
  assert.ok(find('dialog ol li strong'));
  assert.deepEqual(
    tasks()
      .slice(0, -1)
      .map((b) => b.querySelector('small').textContent),
    ['Callers · 1', 'Moves · 1', 'Moves · 2', 'Moves · 3'],
  );
  assert.equal(tasks().at(-1).querySelector('strong').title, coordinator.id);
  await click(tasks()[2]);
  assert.equal(selected(), 2);
  assert.equal(find('dialog h1').textContent, design.title);
  assert.ok(dialog.textContent.includes(moves.objective));
  assert.ok(dialog.textContent.includes(design.instructions));
  assert.equal(find('dialog ol li strong'), null);
  assert.doesNotMatch(dialog.textContent, /Copied|Only src\/editor\.ts:24 calls read/);
  await inDialog('Copy Markdown');
  const plan = await navigator.clipboard.readText();
  assert.ok(plan.includes(design.instructions));
  assert.ok(plan.includes('Moves · Task 2'));
  assert.match(plan, /`plan` .*Markdown.*Destination/);
  assert.doesNotMatch(plan, /schema|JSON/i);
  await inDialog('Close instructions');
  assert.equal(find('dialog'), null);
  assert.equal(button('Save workflow'), undefined);
  assert.deepEqual(requests, [post(workflow)]);
});

test('lead review opens after the last parallel group with its own output contract', async (t) => {
  const requests = await mount(t);
  await click(control('Outputs of review'));
  const lead = control('Preview lead review for review');
  assert.equal(lead.textContent, 'Lead review');
  await click(lead);
  await until(() => find('dialog h1'));
  assert.equal(selected(), 4);
  assert.equal(find('dialog h1').textContent, coordinator.title);
  assert.ok(find('dialog option[value="review"]'));
  assert.match(find('dialog').textContent, /5 of 5 ·/);
  await inDialog('Copy Markdown');
  const raw = await navigator.clipboard.readText();
  assert.ok(raw.includes(coordinator.instructions));
  assert.ok(raw.includes(leadGuide));
  assert.doesNotMatch(raw, /```json|"schema"/);
  assert.ok(!raw.includes(review.instructions));
  assert.deepEqual(requests, [post(workflow)]);
});

test('removing a parallel group ends the stage at the remaining group’s last task', async (t) => {
  const requests = await mount(t);
  await click(control('Outputs of review'));
  await click(control('Edit stage review'));
  assert.match(inspector().textContent, /main agent compares/);
  assert.ok(inspector().querySelector(`a[href*="${bindings.lead_review}"]`));
  assert.match(diagram().textContent, /review decision/);
  await inEditor('Preview lead review');
  await until(() => find('dialog h1'));
  assert.equal(selected(), 4);
  assert.equal(find('dialog h1').textContent, coordinator.title);
  await inDialog('Close instructions');
  t.mock.method(window, 'confirm', () => true);
  await inEditor('Remove group callers');
  assert.match(diagram().textContent, /3 stages · 3 groups · 5 tasks/);
  assert.match(inspector().textContent, /last task/);
  assert.match(find('[aria-label="Stages"]').textContent, /last task/);
  assert.doesNotMatch(
    diagram().textContent,
    /coordinator|lead review|review decision|if selected/i,
  );
  assert.equal(button('Preview lead review for review'), undefined);
  assert.equal(inspector().querySelector(`a[href*="${bindings.lead_review}"]`), null);
  await click(control('Preview second in moves of review'));
  await until(() => find('dialog h1'));
  assert.match(find('dialog').textContent, /3 of 3 · Moves/);
  assert.equal(selected(), 2);
  await inDialog('Close instructions');
  const single = { ...stages[1], groups: [moves], consolidation: 'combine' };
  assert.deepEqual(requests, [
    post(workflow),
    post({ ...workflow, stages: stages.with(1, single) }),
  ]);
  await inEditor('+ Add group');
  assert.match(inspector().textContent, /main agent reviews the combined result/);
  assert.ok(button('Preview lead review for review'));
});

test('preview follows repeated tasks across groups, moves and alias changes without saving', async (t) => {
  const edited = {
    ...moves,
    tasks: [design.id, moves.tasks[0], { task: review.id, as: 'final' }],
    publish: ['first.callers', 'design/extraction.plan', 'final.callers'],
  };
  const draftStage = { ...stages[1], groups: [callers, edited] };
  const draft = { ...workflow, stages: stages.with(1, draftStage) };
  const requests = await mount(t);
  await click(control('Edit group moves in review'));
  assert.equal(field('Objective').value, moves.objective);
  const rows = () => inspector().querySelectorAll('button[title="Preview instructions"]');
  for (const index of [0, 2]) {
    await click(rows()[index]);
    await until(() => find('dialog h1'));
    assert.equal(selected(), index + 1);
    assert.equal(tasks()[index + 1].querySelector('small').textContent, 'Moves · ' + (index + 1));
    assert.equal(find('dialog h1').textContent, review.title);
    await inDialog('Close instructions');
  }
  await inEditor('Move earlier design/extraction');
  const alias = field('Alias', 2);
  await act(async () => alias.focus());
  await change(alias, 'first');
  assert.match(document.body.textContent, /distinct aliases/);
  assert.ok(button('Save workflow').disabled);
  await change(alias, 'final');
  await act(async () => alias.blur());
  assert.equal(button('Save workflow').disabled, false);
  await click(rows()[0]);
  await until(() => find('dialog h1'));
  assert.equal(selected(), 1);
  assert.equal(find('dialog h1').textContent, design.title);
  await inDialog('Close instructions');
  assert.deepEqual(requests, [post(workflow), post(workflow), post(draft)]);
});

test('clipboard refusal keeps the selected Markdown available for manual copying', async (t) => {
  const requests = await mount(t);
  t.mock.method(navigator.clipboard, 'writeText', async () => {
    throw new Error('Denied');
  });
  await click(control('Preview Find reusable behavior in callers of review'));
  await until(() => find('dialog h1'));
  assert.equal(selected(), 0);
  await inDialog('Copy Markdown');
  assert.match(find('dialog [role=status]').textContent, /Select the Markdown manually/);
  await inDialog('Markdown');
  assert.ok(find('dialog pre').textContent.includes(review.instructions));
  assert.deepEqual(requests, [post(workflow)]);
});

test('closing a loading stage prevents a late response from replacing the next preview', async (t) => {
  const pending = Promise.withResolvers();
  const requests = await mount(t, pending.promise);
  await previewStage('evidence');
  await until(() => requests.length === 1);
  assert.match(find('dialog [role=status]').textContent, /Loading instructions/);
  await inDialog('Close instructions');
  await inEditor('Close stage editor');
  await previewStage('review');
  await until(() => find('dialog h1'));
  await act(async () => pending.resolve(preview(stages[2])));
  assert.equal(find('dialog h1').textContent, review.title);
  assert.deepEqual(requests, [post(workflow, 'evidence'), post(workflow)]);
});

test('retry keeps the chosen mode and distinguishes an excluded stage from an error', async (t) => {
  const failure = Response.json(
    { kind: 'failed_precondition', message: 'Missing task' },
    { status: 400 },
  );
  const excluded = { scope: 'Stage excluded from plan mode.', assignments: [] };
  const requests = await mount(t, preview(stages[2]), failure, excluded);
  await previewStage('evidence');
  await until(() => find('dialog h1'));
  assert.equal(find('dialog h1').textContent, evidence.title);
  assert.match(find('dialog').textContent, /1 of 1 · Record/);
  await change(find('select[aria-label="Preview mode"]'), 'plan', 'change');
  await until(() => button('Retry'));
  assert.match(find('dialog [role=alert]').textContent, /Missing task/);
  assert.equal(button('Copy Markdown'), undefined);
  await inDialog('Retry');
  await until(() => find('dialog [role=status]')?.textContent === excluded.scope);
  assert.equal(find('dialog [role=alert]'), null);
  assert.equal(button('Copy Markdown'), undefined);
  const expected = post(workflow, 'evidence', 'plan');
  assert.deepEqual(requests, [post(workflow, 'evidence'), expected, expected]);
});

test('a custom approval is labeled for the owner and cannot share its stage with another task', async (t) => {
  const approval = {
    ...design,
    id: 'ui/consent',
    description: 'Require owner consent.',
    outputs: {
      consent: {
        type: 'data',
        description: 'Reviewed proposal',
        schema: { type: 'object', required: ['digest'] },
        verify: ['approval'],
      },
    },
  };
  const decision = {
    name: 'decision',
    groups: [
      {
        name: 'owner',
        objective: 'Review the selected design.',
        tasks: [{ task: approval.id, as: 'consent' }],
      },
    ],
  };
  let current = { ...workflow, stages: [stages[0], decision] };
  const writes = [];
  api(t, (path, body, method) => {
    if (path === '/api/catalog' && method === 'GET')
      return { ...catalog, workflows: [current], tasks: [...catalog.tasks, approval] };
    if (path === '/api/workflow-previews')
      return preview(
        body.workflow.stages.find((s) => s.name === body.stage),
        [...catalog.tasks, approval],
      );
    if (path === '/api/catalog/workflow/package-review' && method === 'PUT') {
      writes.push(body);
      current = body;
      return current;
    }
  });
  await renderComponent(t, Studio)({ views: ['workflow'] });
  await until(() => button('Edit stage decision'));
  await click(control('Edit stage decision'));
  const objective = 'Check the exact proposal before accepting it.';
  await change(field('Objective'), objective);
  const input = field('Add task');
  await act(async () => input.focus());
  await change(input, review.id);
  await until(() => find('[role=option]'));
  await click(find('[role=option]'));
  assert.ok(button('Remove ' + review.id, inspector()));
  assert.match(document.body.textContent, /Put approval in its own stage/);
  assert.ok(button('Save workflow').disabled);
  assert.deepEqual(writes, []);
  assert.equal(field('Objective').value, objective);
  await inEditor('Remove ' + review.id);
  assert.equal(button('Save workflow').disabled, false);
  await click('Save workflow');
  await until(() => diagram() && !button('Save workflow'));
  assert.deepEqual(writes, [
    {
      ...workflow,
      stages: [stages[0], { ...decision, groups: [{ ...decision.groups[0], objective }] }],
    },
  ]);
  await click(control('Preview consent in owner of decision'));
  await until(() => find('dialog h1'));
  assert.ok(find('[aria-label="Owner approval"]'));
  await inDialog('Copy Markdown');
  assert.match(await navigator.clipboard.readText(), /Only the owner can approve/);
  assert.equal(tasks().length, 1);
  await inDialog('Close instructions');
  await click(control('Preview Plan an extraction in moves of scope'));
  await until(() => find('dialog h1'));
  assert.ok(find('[aria-label="Agent instructions"]'));
  assert.doesNotMatch(find('dialog').textContent, /Only the owner can approve/);
});
