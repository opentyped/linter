import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { Window } from 'happy-dom';
import { act, createElement } from 'react';
import { runnerImport } from 'vite';

const window = new Window({ url: 'http://localhost/' });
const { document } = window;
Object.assign(globalThis, { window, document, IS_REACT_ACT_ENVIRONMENT: true });
for (const key of [
  'HTMLElement',
  'Node',
  'getComputedStyle',
  'ResizeObserver',
  'requestAnimationFrame',
  'cancelAnimationFrame',
])
  globalThis[key] = window[key];
after(() => window.happyDOM.close());

const { createRoot } = await import('react-dom/client');
const config = { resolve: { alias: { '@': process.cwd() + '/src' } } };
const {
  module: { Library },
} = await runnerImport('./src/_components/studio/library.tsx', config);
const {
  module: { Editor },
} = await runnerImport('./src/_components/studio/editor.tsx', {
  ...config,
  // The Node runner cannot load React Flow's stylesheet. Supply stages through the editor.
  plugins: [
    {
      name: 'omit-workflow-canvas',
      transform(_, id) {
        if (id.endsWith('/studio/graph.tsx')) return 'export function Graph() { return null; }';
      },
    },
  ],
});

const task = {
  id: 'ui/check',
  description: 'Check',
  skills: [],
  when: '',
  goal: '',
  done: '',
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
  assert.equal(button('Save task').disabled, false);
  await act(async () => button('Save task').click());
  assert.equal(save.mock.calls[0].arguments[0].id, 'ui/write');
  await act(async () => button('Reset').click());
  assert.equal(input.value, 'ui/');
  assert.ok(button('Save task').disabled);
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

test('library search preserves group and entry order, full IDs and group creation', async (t) => {
  const render = mount(t, Library);
  const pick = t.mock.fn();
  await render({ view: 'skill', selected: 'other/write', pick });
  assert.deepEqual(
    entries().map((b) => b.textContent),
    ['write', 'read', 'write'],
  );
  assert.equal(entries()[2].getAttribute('aria-current'), 'true');
  await type('  UI/  ');
  assert.deepEqual(
    entries().map((b) => b.textContent),
    ['write', 'read'],
  );
  assert.equal(document.querySelector('[aria-current=true]'), null);
  await act(async () => entries()[0].click());
  await act(async () => document.querySelector('[title="New skill in ui"]').click());
  await act(async () => button('+ New skill').click());
  assert.deepEqual(
    pick.mock.calls.map((call) => call.arguments),
    [['ui/write'], [undefined, 'ui'], []],
  );
});

test('workflow and run rows display details but search only IDs and labels', async (t) => {
  const render = mount(t, Library);
  const runs = [
    { id: 12, name: 'design', status: 'pending' },
    { id: 7, name: 'cleanup', status: 'complete' },
  ];
  const pick = t.mock.fn();
  await render({ view: 'workflow', runs, pick });
  assert.equal(entries()[0].firstChild.textContent, 'design');
  assert.equal(entries()[0].querySelector('small').textContent, '1 stages');
  await type('stages');
  assert.ok(!entries().length);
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
  assert.equal(document.querySelector('p').textContent, 'No matches');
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
