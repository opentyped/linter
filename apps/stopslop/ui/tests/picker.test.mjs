import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { Window } from 'happy-dom';
import { act, createElement } from 'react';
import { studio } from './studio.mjs';

const window = new Window();
Object.assign(globalThis, { window, document: window.document, IS_REACT_ACT_ENVIRONMENT: true });
for (const key of [
  'Node',
  'HTMLElement',
  'DocumentFragment',
  'MutationObserver',
  'ResizeObserver',
  'Element',
  'getComputedStyle',
  'requestAnimationFrame',
  'cancelAnimationFrame',
])
  globalThis[key] = window[key];
globalThis.Request = class extends Request {
  constructor(input, options) {
    super(typeof input === 'string' ? new URL(input, 'http://localhost') : input, options);
  }
};
after(() => window.happyDOM.close());
const { createRoot } = await import('react-dom/client');
let respond;
globalThis.fetch = (request) => respond(request);
const vite = await studio();
const { Actions } = await vite.ssrLoadModule('/src/pages/tools/_components/actions/index.tsx');
const button = (label) =>
  [...document.querySelectorAll('button')].find((el) => el.textContent === label);
const click = (label) => act(async () => button(label).click());
async function select(id, index = 0) {
  const input = document.querySelectorAll('input[aria-hidden="true"]')[index];
  assert.ok(input, 'expected a run selector');
  await act(async () => {
    Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value').set.call(
      input,
      String(id),
    );
    input.dispatchEvent(new window.Event('change', { bubbles: true }));
  });
}

async function mount(t, action = 'status') {
  const tool = { name: 'workflow_' + action, description: 'Workflow test' };
  const calls = [];
  const ids = [9, 7];
  const workflow = (id) => (action === 'apply' && id === 7 ? 'start_existing' : 'design');
  const step = {};
  respond = async (request) => {
    const path = new URL(request.url).pathname;
    calls.push(path);
    if (path === '/api/runs')
      return Response.json(ids.map((id) => ({ id, name: workflow(id), status: 'pending' })));
    if (path === '/api/runs/7' || path === '/api/runs/9') {
      const id = Number(path.split('/').at(-1));
      const done = (operation, position) => ({
        operation,
        position,
        status: 'done',
        note: 'fixture',
      });
      return Response.json({
        id,
        name: workflow(id),
        request: 'Saved run',
        marks: ['active'],
        items: [
          done('proposal', 1),
          done('approval', 2),
          {
            position: 3,
            operation: action,
            status: 'pending',
            stage: 'test',
            ...step,
            task: {
              id: 'test/run',
              when: 'On edit',
              goal: 'Check',
              done: 'Checked',
              example: 'A **new route** has a test.',
            },
          },
        ],
      });
    }
    if (path === '/api/tools/' + tool.name) {
      const body = await request.json();
      calls.push(body);
      return Response.json({ result: 'Result for ' + (body.run ?? 'latest') });
    }
    throw new Error(path);
  };
  const root = createRoot(document.body);
  t.after(async () => {
    await act(() => root.unmount());
  });
  await act(async () => root.render(createElement(Actions, { tool, onProjectChange: () => {} })));
  return { calls, ids, step };
}

test('a missing selection cannot submit Latest until it is explicitly chosen', async (t) => {
  const { calls, ids } = await mount(t);
  await select(7);
  ids.pop();
  await click('Refresh');
  assert.match(document.body.textContent, /#7.*unavailable/i);
  assert(!button('View status') || button('View status').disabled);
  assert.deepEqual(calls, ['/api/runs', '/api/runs']);
  await select('');
  await click('View status');
  assert.deepEqual(calls.slice(2), ['/api/tools/workflow_status', {}]);
});

test('a status read leaves the list alone and changing runs clears old output', async (t) => {
  const { calls } = await mount(t);
  await select(7);
  await click('View status');
  assert.match(document.body.textContent, /Result for 7/);
  assert.deepEqual(calls, ['/api/runs', '/api/tools/workflow_status', { run: 7 }]);
  await select(9);
  assert.doesNotMatch(document.body.textContent, /Result for 7/);
});

for (const [action, label] of [
  ['mark', 'Mark progress'],
  ['apply', 'Apply specification and lock'],
]) {
  test(`${action} requires the selected run to be present and reloads it on restoration`, async (t) => {
    const { calls, ids } = await mount(t, action);
    await select(7);
    assert.ok(button(label));
    if (action === 'apply') assert.match(document.body.textContent, /#7 · start_existing/);
    ids.pop();
    await click('Refresh');
    assert.match(document.body.textContent, /#7.*unavailable/i);
    assert(!button(label));
    ids.push(7);
    await click('Refresh');
    assert.ok(button(label));
    assert.deepEqual(calls, ['/api/runs', '/api/runs/7', '/api/runs', '/api/runs', '/api/runs/7']);
  });
}

const field = () => document.querySelector('textarea:not([aria-hidden])');
async function typeNote(text) {
  await act(async () => {
    Object.getOwnPropertyDescriptor(window.HTMLTextAreaElement.prototype, 'value').set.call(
      field(),
      text,
    );
    field().dispatchEvent(new window.Event('input', { bubbles: true }));
  });
}

test('refresh and switching runs retain only the matching draft until submitted', async (t) => {
  const { calls } = await mount(t, 'mark');
  await select(7);
  for (let i = 0; i < 100 && !document.body.textContent.includes('Worked example'); i++)
    await act(async () => new Promise((resolve) => setTimeout(resolve, 10)));
  assert.match(document.body.textContent, /Worked example/);
  assert.match(document.body.textContent, /A new route has a test/);
  assert.equal(field().value, '');
  await typeNote('seven');
  await click('Refresh');
  assert.equal(field().value, 'seven');
  await select(9);
  assert.equal(field().value, '');
  await typeNote('nine');
  await select(7);
  assert.equal(field().value, 'seven');
  await select('active', 1);
  await click('Mark progress');
  assert.ok(calls.some((body) => body.run === 7 && body.note === 'seven'));
  assert.equal(field().value, '');
  await select(9);
  assert.equal(field().value, 'nine');
});

test('changed evidence or completion leaves a proposal available only for copying', async (t) => {
  const { step } = await mount(t, 'mark');
  step.operation = 'proposal';
  await select(7);
  await typeNote('draft spec');
  step.note = 'saved elsewhere';
  await click('Refresh');
  assert.equal(field().value, '');
  assert.equal(document.querySelector('details pre').textContent, 'draft spec');
  await typeNote('another draft');
  step.status = 'done';
  await click('Refresh');
  assert.equal(field(), null);
  assert.match(document.body.textContent, /another draft/);
});
