import assert from 'node:assert/strict';
import { test } from 'node:test';
import { act } from 'react';
import { api, button, change, click, field, select, setup, studio, until } from './studio.mjs';

const renderComponent = await setup();
const { EditorView } = await import('@codemirror/view');
const vite = await studio();
const { Library } = await vite.ssrLoadModule('/src/_components/studio/library.tsx');
const { Editor } = await vite.ssrLoadModule('/src/_components/studio/editor.tsx');

const { Studio } = await vite.ssrLoadModule('/src/_components/studio/index.tsx');

const report = {
  type: 'data',
  description: 'Focus after Escape',
  schema: { type: 'object', required: ['focus'] },
};
const task = {
  id: 'ui/check',
  description: 'Check',
  skills: [],
  when: 'A dialog opens',
  instructions: 'Press Escape',
  done: '- **Deliverable** A keyboard test for Help.\n- **Check** Escape returns focus to Help.',
  example: '',
  outputs: { report },
};
const group = { name: 'keys', objective: 'Check keyboard access', tasks: [task.id] };
const stage = { name: 'review', groups: [group] };
const workflow = { id: 'dialogs', description: 'Review keyboard navigation', stages: [stage] };
const catalog = {
  skills: ['ui/write', 'other/write', 'ui/read'].map((id) => ({ id, body: 'Instructions' })),
  tasks: [task],
  workflows: [workflow],
  origins: {
    'task/ui/check': 'project',
    'workflow/dialogs': 'project',
    'skill/ui/write': 'builtin',
    'skill/ui/read': 'override',
    'skill/other/write': 'project',
  },
};

function mount(t, Component) {
  const render = renderComponent(t, Component);
  return (props) => render({ catalog, ...props });
}

const type = (value, input = document.querySelector('input')) => change(input, value);
const entries = () => [...document.querySelectorAll('button[aria-current]')];

const stub = '- **Input** \n- **Action** \n- **Result** ';
const source = (label) =>
  EditorView.findFromDOM(document.querySelector(`.cm-content[aria-label="${label}"]`));

async function exampleView() {
  const editor = () => document.querySelector('.cm-content[aria-label="Worked example"]');
  await until(editor);
  return EditorView.findFromDOM(editor());
}

function replace(view, insert) {
  return act(async () =>
    view.dispatch({ changes: { from: 0, to: view.state.doc.length, insert } }),
  );
}

test('a new task checks the full ID within its own kind and preserves the group on reset', async (t) => {
  const render = mount(t, Editor);
  const save = t.mock.fn();
  await render({ kind: 'task', group: 'ui', dirty: t.mock.fn(), save });
  const input = document.querySelector('input');
  assert.equal(input.value, 'ui/');
  await type('ui/Check');
  assert.match(document.body.textContent, /Enter a valid name/);
  assert.ok(button('Save task').disabled);
  await type('ui/check');
  assert.match(document.body.textContent, /Name already in use/);
  assert.ok(button('Save task').disabled);
  await type('ui/write');
  assert.ok(button('Save task').disabled);
  await type('Review keyboard navigation', document.querySelector('textarea'));
  const view = await exampleView();
  assert.equal(view.state.doc.toString(), stub);
  await replace(source('When'), task.when);
  await replace(source('Instructions'), task.instructions);
  await replace(source('Done when'), task.done);
  assert.match(document.body.textContent, /three worked example bullets/);
  assert.match(document.body.textContent, /Indent with 0–3 spaces \(no tabs\)/);
  assert.ok(button('Save task').disabled);
  const example =
    '  - **Input** `src/help.ts` opens **Help**.  \n \n   - **Action**  Press Escape.\n - **Result** Focus returns to Help.\n';
  await replace(view, example);
  assert.match(document.body.textContent, /Add an output/);
  assert.ok(button('Save task').disabled);
  await click('+ Add output');
  await type('report', field('Output name'));
  await type(report.description, field('Output description'));
  for (const invalid of ['{', '[]', '{}']) {
    await type(invalid, field('Inline JSON Schema'));
    assert.match(document.body.textContent, /nonempty JSON Schema object for report/);
    assert.ok(button('Save task').disabled);
  }
  await type(JSON.stringify(report.schema), field('Inline JSON Schema'));
  const checks = field('Additional checks');
  await act(async () => checks.focus());
  await change(checks, 'review');
  await until(() => document.querySelector('[role=option]'));
  const option = document.querySelector('[role=option]');
  assert.equal(option.textContent, 'review');
  await click(option);
  await click('+ Add output');
  await type('report', field('Output name', 1));
  assert.match(document.body.textContent, /unique output names/);
  assert.ok(button('Save task').disabled);
  await type('notes', field('Output name', 1));
  await type('Test notes', field('Output description', 1));
  await select('Type', 'document', 1);
  assert.match(document.body.textContent, /template ID for notes/);
  assert.ok(button('Save task').disabled);
  await type('review', field('Template ID'));
  await click(document.querySelectorAll('[aria-label="Task outputs"] input[type=checkbox]')[1]);
  assert.equal(button('Save task').disabled, false);
  const preview = document.querySelector('[aria-label="Worked example preview"]');
  assert.equal(preview.querySelectorAll('li').length, 3);
  assert.ok([...preview.querySelectorAll('strong')].some((node) => node.textContent === 'Help'));
  await act(async () => button('Save task').click());
  assert.deepEqual(save.mock.calls[0].arguments[0], {
    ...task,
    id: 'ui/write',
    description: 'Review keyboard navigation',
    example,
    outputs: {
      report: { ...report, verify: ['review'] },
      notes: { type: 'document', template: 'review', description: 'Test notes', optional: true },
    },
  });
  await click('Discard edits');
  const reset = await exampleView();
  assert.equal(reset.state.doc.toString(), stub);
  assert.equal(field('Group/name').value, 'ui/');
  assert.ok(!button('Remove output'));
  assert.ok(button('Save task').disabled);
});

test('a missing example stays empty until the user inserts the template', async (t) => {
  const render = mount(t, Editor);
  const save = t.mock.fn();
  const dirty = t.mock.fn();
  await render({ kind: 'task', original: task, dirty, save });
  const view = await exampleView();
  assert.equal(view.state.doc.toString(), '');
  assert.deepEqual(
    dirty.mock.calls.map((c) => c.arguments),
    [[false]],
  );
  assert.match(document.body.textContent, /needs a worked example/);
  await act(async () => button('Insert template').click());
  assert.equal(view.state.doc.toString(), stub);
  assert.ok(button('Save task').disabled);
  await click('Discard edits');
  const reset = await exampleView();
  assert.equal(reset.state.doc.toString(), '');
  assert.equal(save.mock.callCount(), 0);
});

test('worked examples treat NEL as whitespace and BOM as content', async (t) => {
  const render = mount(t, Editor);
  await render({ kind: 'task', original: task, dirty: t.mock.fn() });
  const view = await exampleView();
  const bullets =
    '- **Input** `src/help.ts` opens Help.\n- **Action** Press Escape.\n- **Result** ';

  await replace(view, bullets + 'Help closes.\n\u0085');
  assert.equal(button('Save task').disabled, false, 'a NEL-only line is blank');
  await replace(view, bullets + 'Help closes.\n\ufeff');
  assert.ok(button('Save task').disabled, 'a BOM-only line is an extra line');
  await replace(view, bullets + '\u0085');
  assert.ok(button('Save task').disabled, 'NEL leaves the result empty');
  await replace(view, bullets + '\ufeff');
  assert.equal(button('Save task').disabled, false, 'BOM counts as result text');
});

test('existing Markdown is preserved and malformed worked examples block saving', async (t) => {
  const render = mount(t, Editor);
  const save = t.mock.fn();
  const original = { ...task, example: 'Open **Help**.' };
  await render({ kind: 'task', original, dirty: t.mock.fn(), save });
  const view = await exampleView();
  assert.equal(view.state.doc.toString(), original.example);
  await type('Edited', document.querySelector('textarea'));
  assert.ok(button('Save task').disabled);
  const input = '- **Input** `src/help.ts` opens Help.';
  const action = '- **Action** Press Escape.';
  const result = '- **Result** Help closes.';
  for (const lines of [
    ['x'],
    [input.replace('src/help.ts', '../help.ts'), action, result],
    [input.replace('src/help.ts', '/help.ts'), action, result],
    [input, action],
    [input, action, '- **Result**   '],
    [action, input, result],
    [input, '- **action** Press Escape.', result],
    [input, '- **Action**Press Escape.', result],
    [input, '- **Action**\tPress Escape.', result],
    [input, action, result].map((line) => '    ' + line),
    [input, action, result].map((line) => '\t' + line),
    [input, action, result, 'Extra'],
  ]) {
    const example = lines.join('\n');
    await replace(view, example);
    assert.ok(button('Save task').disabled, example);
  }
  await replace(view, [input, action, result].join('\n'));
  assert.equal(button('Save task').disabled, false);
  await click('Discard edits');
  const reset = await exampleView();
  assert.equal(reset.state.doc.toString(), original.example);
  assert.equal(save.mock.callCount(), 0);
});

test('workflow name errors take precedence over missing descriptions and group objectives', async (t) => {
  const render = mount(t, Editor);
  await render({ kind: 'workflow', group: '', dirty: t.mock.fn() });
  await type('dialogs');
  assert.match(document.body.textContent, /Name already in use/);
  assert.doesNotMatch(document.body.textContent, /Add a workflow description/);
  await type('new-design');
  assert.match(document.body.textContent, /Add a workflow description/);
  await type('Review a form', field('Workflow description'));
  assert.match(document.body.textContent, /Add a group objective/);
  assert.ok(button('Save workflow').disabled);
});

test('existing workflows keep their ID and require nonempty stages with valid unique names', async (t) => {
  const render = mount(t, Editor);
  const withGroup = (patch) => [{ ...stage, groups: [{ ...group, ...patch }] }];
  const cases = [
    [[], 'Add a stage'],
    [[{ ...stage, groups: [] }], 'Add a group'],
    [[{ ...stage, name: 'Bad' }], 'Use lowercase letters, digits, - or _ in stage IDs'],
    [[stage, stage], 'Use unique stage names'],
    [[{ ...stage, groups: [group, group] }], 'Use unique group names'],
    [[{ ...stage, consolidation: 'compare' }], 'Compare needs two or more groups'],
    [withGroup({ tasks: [] }), 'Add a task'],
    [withGroup({ tasks: [task.id, task.id] }), 'Use distinct aliases'],
    [withGroup({ publish: ['ui/check.missing'] }), 'Choose distinct outputs'],
    [withGroup({ scope: ['../src/**'] }), 'Use project-relative globs'],
    [[stage, { ...stage, name: 'next_2-a' }], ''],
  ];
  for (const [key, [stages, issue]] of cases.entries()) {
    const original = { ...workflow, stages };
    await render({ key, original, kind: 'workflow', dirty: t.mock.fn(), start: t.mock.fn() });
    if (issue) assert.ok(button('Save workflow').disabled);
    else assert.equal(button('Save workflow'), undefined);
    assert.equal(!!button('Start run'), !issue);
    await type('Edited', document.querySelector('textarea'));
    assert.ok(!button('Start run'));
    assert.doesNotMatch(document.body.textContent, /Name already in use/);
    if (issue) assert.ok(document.body.textContent.includes(issue), issue);
    assert.equal(button('Save workflow').disabled, !!issue);
  }
});

test('library search preserves order, distinguishes full IDs and shows skill headings', async (t) => {
  const render = mount(t, Library);
  const pick = t.mock.fn();
  const skills = catalog.skills.with(0, { id: 'ui/write', body: '# Edit a dialog\n\nUse Escape.' });
  await render({ view: 'skill', selected: 'other/write', pick, catalog: { ...catalog, skills } });
  assert.deepEqual(
    entries().map((b) => [b.firstChild.textContent, b.querySelector('small').textContent]),
    [
      ['write', 'Built-in'],
      ['read', 'Override'],
      ['write', 'Project'],
    ],
  );
  assert.equal(entries()[2].getAttribute('aria-current'), 'true');
  await act(async () => entries()[2].click());
  assert.equal(pick.mock.callCount(), 0);
  await type('  UI/  ');
  assert.deepEqual(
    entries().map((b) => b.getAttribute('aria-label')),
    ['ui/write', 'ui/read'],
  );
  assert.equal(document.querySelector('[aria-current=true]'), null);
  await type('dialog');
  assert.equal(entries().length, 1);
  assert.equal(entries()[0].querySelector('small').textContent, 'Edit a dialog');
  await act(async () => entries()[0].click());
  await act(async () => document.querySelector('[title="New skill in ui"]').click());
  await act(async () => button('+ New skill').click());
  assert.deepEqual(
    pick.mock.calls.map((call) => call.arguments),
    [['ui/write'], [undefined, 'ui'], []],
  );
});

test('workflow searches match the description and project origin', async (t) => {
  const render = mount(t, Library);
  await render({ view: 'workflow' });
  assert.equal(entries()[0].firstChild.textContent, 'Dialogs');
  assert.equal(entries()[0].getAttribute('aria-label'), workflow.id);
  await type('keyboard');
  assert.equal(entries()[0].querySelector('small').textContent, workflow.description);
  await type(' PROJECT ');
  assert.equal(entries().length, 1);
  await type('built-in');
  assert.equal(entries().length, 0);
});

test('an empty library distinguishes an empty query from a search with no results', async (t) => {
  const render = mount(t, Library);
  await render({ view: 'task', catalog: { ...catalog, tasks: [] } });
  assert.equal(document.querySelector('p').textContent, 'No tasks yet');
  await type('   ');
  assert.equal(document.querySelector('p').textContent, 'No tasks yet');
  await type('missing');
  assert.equal(document.querySelector('p').textContent, 'No matches');
});

test('compare, save and reset a full task override through the catalog API', async (t) => {
  const builtin = {
    ...task,
    example:
      '- **Input** `src/help.ts` opens Help.\n- **Action** Press Escape.\n- **Result** Help closes.',
  };
  const path = '/api/catalog/task/ui%2Fcheck';
  let current = builtin;
  const calls = api(t, (url, body, method) => {
    const origin = current === builtin ? 'builtin' : 'override';
    if (url === '/api/catalog')
      return {
        ...catalog,
        tasks: [current],
        origins: { ...catalog.origins, 'task/ui/check': origin },
      };
    if (url !== path) return;
    if (method === 'GET') return { current, builtin, origin };
    if (method === 'PUT') {
      current = body;
      return current;
    }
    if (method === 'DELETE') {
      current = builtin;
      return {};
    }
  });
  const render = renderComponent(t, Studio);
  await render({ views: ['task'] });
  await exampleView();
  assert.ok(button('Save override').disabled);
  assert.ok(!button('Delete'));
  await type('Record restored focus', field('Output description'));
  await click('Compare with built-in');
  const dialog = () => document.querySelector('[role=dialog]');
  await until(() => dialog()?.querySelector('h3'));
  assert.equal(dialog().querySelector('h3').textContent, 'outputs › report › description');
  assert.match(dialog().textContent, /Unsaved draft/);
  assert.deepEqual(
    [...dialog().querySelectorAll('pre')].map((el) => el.textContent),
    [report.description, 'Record restored focus'],
  );
  await click('Close');
  await click('Save override');
  await until(() => button('Reset to built-in'));
  assert.ok(button('Save task').disabled);
  await click('Compare with built-in');
  await until(() => dialog()?.textContent.includes('Saved definition'));
  await click('Close');
  const confirm = t.mock.method(window, 'confirm', () => false);
  await click('Reset to built-in');
  assert.equal(field('Output description').value, 'Record restored focus');
  confirm.mock.mockImplementation(() => true);
  await click('Reset to built-in');
  await until(() => button('Save override'));
  assert.equal(field('Output description').value, report.description);
  assert.deepEqual(calls, [
    ['GET', '/api/catalog', null],
    ['GET', path, null],
    [
      'PUT',
      path,
      { ...builtin, outputs: { report: { ...report, description: 'Record restored focus' } } },
    ],
    ['GET', '/api/catalog', null],
    ['GET', path, null],
    ['DELETE', path, {}],
    ['GET', '/api/catalog', null],
  ]);
});
