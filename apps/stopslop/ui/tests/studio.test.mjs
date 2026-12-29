import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { Window } from 'happy-dom';
import { act, createElement } from 'react';
import { studio } from './studio.mjs';

const window = new Window({ url: 'http://localhost/' });
const { document } = window;
Object.assign(globalThis, { window, document, IS_REACT_ACT_ENVIRONMENT: true });
for (const key of [
  'HTMLElement',
  'Element',
  'DocumentFragment',
  'MutationObserver',
  'Node',
  'getComputedStyle',
  'ResizeObserver',
  'requestAnimationFrame',
  'cancelAnimationFrame',
])
  globalThis[key] = window[key];
after(() => window.happyDOM.close());

const { createRoot } = await import('react-dom/client');
const { EditorView } = await import('@codemirror/view');
const vite = await studio();
const { Library } = await vite.ssrLoadModule('/src/_components/studio/library.tsx');
const { Editor } = await vite.ssrLoadModule('/src/_components/studio/editor.tsx');

const task = {
  id: 'ui/check',
  description: 'Check',
  skills: [],
  when: 'A dialog opens',
  goal: 'Press Escape',
  done: '- **Deliverable** A keyboard test for Help.\n- **Check** Escape returns focus to Help.',
  example: '',
  delegate: false,
};
const stage = { name: 'review', tasks: [task.id] };
const workflow = { id: 'design', description: 'Design', steps: [stage] };
const catalog = {
  skills: ['ui/write', 'other/write', 'ui/read'].map((id) => ({ id, body: 'Instructions' })),
  tasks: [task],
  workflows: [workflow],
};

function mount(t, Component) {
  const root = createRoot(document.body);
  t.after(() => act(async () => root.unmount()));
  return (props) => act(async () => root.render(createElement(Component, { catalog, ...props })));
}

function type(value, input = document.querySelector('input')) {
  return act(async () => {
    Object.getOwnPropertyDescriptor(Object.getPrototypeOf(input), 'value').set.call(input, value);
    input.dispatchEvent(new window.Event('input', { bubbles: true }));
  });
}

const button = (name) =>
  [...document.querySelectorAll('button')].find((b) => b.textContent === name);
const entries = () => [...document.querySelectorAll('button[aria-current]')];

const stub = '- **Input** \n- **Action** \n- **Result** ';
const source = (label) =>
  EditorView.findFromDOM(document.querySelector(`.cm-content[aria-label="${label}"]`));

async function exampleView() {
  const editor = () => document.querySelector('.cm-content[aria-label="Worked example"]');
  for (let i = 0; i < 100 && !editor(); i++)
    await act(async () => new Promise((resolve) => setTimeout(resolve, 10)));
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
  await replace(source('Instructions'), task.goal);
  await replace(source('Done when'), task.done);
  assert.match(document.body.textContent, /three worked example bullets/);
  assert.match(document.body.textContent, /Indent with 0–3 spaces \(no tabs\)/);
  assert.ok(button('Save task').disabled);
  const example =
    '  - **Input** `src/help.ts` opens **Help**.  \n \n   - **Action**  Press Escape.\n - **Result** Focus returns to Help.\n';
  await replace(view, example);
  assert.equal(button('Save task').disabled, false);
  const preview = document.querySelector('[aria-label="Worked example preview"]');
  assert.equal(preview.querySelectorAll('li').length, 3);
  assert.ok([...preview.querySelectorAll('strong')].some((node) => node.textContent === 'Help'));
  await act(async () => button('Save task').click());
  assert.equal(save.mock.calls[0].arguments[0].id, 'ui/write');
  assert.equal(save.mock.calls[0].arguments[0].example, example);
  await act(async () => button('Reset').click());
  assert.equal(view.state.doc.toString(), stub);
  assert.equal(input.value, 'ui/');
  assert.ok(button('Save task').disabled);
});

test('a missing example stays empty until the user inserts the template', async (t) => {
  const render = mount(t, Editor);
  const save = t.mock.fn();
  const dirty = t.mock.fn();
  await render({ kind: 'task', original: task, dirty, save });
  const view = await exampleView();
  assert.equal(view.state.doc.toString(), '');
  assert.equal(dirty.mock.callCount(), 0);
  assert.match(document.body.textContent, /needs a worked example/);
  await act(async () => button('Insert template').click());
  assert.equal(view.state.doc.toString(), stub);
  assert.ok(button('Save task').disabled);
  await act(async () => button('Reset').click());
  assert.equal(view.state.doc.toString(), '');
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

test('legacy Markdown is preserved and malformed worked examples block saving', async (t) => {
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
  await act(async () => button('Reset').click());
  assert.equal(view.state.doc.toString(), original.example);
  assert.equal(save.mock.callCount(), 0);
});

test('workflow name errors take precedence over a missing task', async (t) => {
  const render = mount(t, Editor);
  await render({ kind: 'workflow', group: '', dirty: t.mock.fn() });
  await type('design');
  assert.match(document.body.textContent, /Name already in use/);
  assert.doesNotMatch(document.body.textContent, /Add at least one task/);
  await type('new-design');
  assert.match(document.body.textContent, /Add at least one task per stage/);
  assert.ok(button('Save workflow').disabled);
});

test('existing workflows keep their ID and require nonempty stages with valid unique names', async (t) => {
  const render = mount(t, Editor);
  const invalid = { ...stage, name: 'Bad' };
  const missing = 'Add at least one task per stage';
  const cases = [
    [[], missing],
    [[stage, { name: 'Bad', tasks: [] }], missing],
    [[invalid, invalid], 'Use lowercase stage names with digits, - or _'],
    [[stage, stage], 'Use unique stage names'],
    [[stage, { ...stage, name: 'next_2-a' }], ''],
  ];
  for (const [key, [steps, issue]] of cases.entries()) {
    const original = { ...workflow, steps };
    await render({ key, original, kind: 'workflow', dirty: t.mock.fn() });
    assert.ok(button('Save workflow').disabled);
    if (!issue) assert.ok(button('Start run'));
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
    entries().map((b) => b.textContent),
    ['write', 'read', 'write'],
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

test('workflow and run search includes the stage count and visible status', async (t) => {
  const render = mount(t, Library);
  const runs = [
    { id: 12, name: 'design', status: 'pending' },
    { id: 7, name: 'cleanup', status: 'complete' },
  ];
  const pick = t.mock.fn();
  await render({ view: 'workflow', runs, pick });
  assert.equal(entries()[0].firstChild.textContent, 'design');
  assert.equal(entries()[0].querySelector('small').textContent, '1 stage');
  await type('1 stage');
  assert.equal(entries().length, 1);
  await render({ key: 'run', view: 'run', runs, selected: '7', pick });
  assert.equal(document.querySelector('[aria-current=true]'), null);
  assert.deepEqual(
    entries().map((b) => [b.firstChild.textContent, b.querySelector('small').textContent]),
    [
      ['#12 · design', 'pending'],
      ['#7 · cleanup', 'Complete'],
    ],
  );
  assert.ok(!button('+ New run'));
  await render({ key: 'run', view: 'run', runs, selected: 7, pick });
  await type('  ClEaN  ');
  assert.equal(entries().length, 1);
  assert.equal(entries()[0].getAttribute('aria-current'), 'true');
  await act(async () => entries()[0].click());
  assert.deepEqual(pick.mock.calls[0].arguments, [7]);
  await type('12');
  assert.equal(entries()[0].firstChild.textContent, '#12 · design');
  await type('complete');
  assert.equal(entries().length, 1);
  assert.equal(entries()[0].firstChild.textContent, '#7 · cleanup');
});

test('an empty library distinguishes an empty query from a search with no results', async (t) => {
  const render = mount(t, Library);
  await render({ view: 'task', catalog: { ...catalog, tasks: [] } });
  assert.equal(document.querySelector('p').textContent, 'No tasks yet');
  await type('   ');
  assert.equal(document.querySelector('p').textContent, 'No tasks yet');
  await type('missing');
  assert.equal(document.querySelector('p').textContent, 'No matches');
  await render({ key: 'run', view: 'run', runs: [] });
  assert.equal(document.querySelector('p').textContent, 'Start a run from a saved workflow.');
});
