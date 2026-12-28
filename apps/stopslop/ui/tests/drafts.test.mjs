import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { Window } from 'happy-dom';
import { act, createElement } from 'react';
import { createServer } from 'vite';

const window = new Window({ url: 'http://localhost/' });
const { document } = window;
Object.assign(globalThis, { window, document, IS_REACT_ACT_ENVIRONMENT: true });
for (const key of [
  'Node',
  'HTMLElement',
  'DocumentFragment',
  'Element',
  'getComputedStyle',
  'MutationObserver',
  'ResizeObserver',
  'requestAnimationFrame',
  'cancelAnimationFrame',
  'FormData',
])
  globalThis[key] = window[key];
globalThis.Request = class extends Request {
  constructor(input, options) {
    super(typeof input === 'string' ? new URL(input, window.location.href) : input, options);
  }
};
const { createRoot } = await import('react-dom/client');
const { EditorView } = await import('@codemirror/view');
const { createMemoryRouter, RouterProvider, useParams } = await import('react-router');
const vite = await createServer({
  configFile: false,
  server: { middlewareMode: true, hmr: false, ws: false, watch: null },
  resolve: { alias: { '@': process.cwd() + '/src' } },
  plugins: [
    {
      name: 'omit-workflow-canvas',
      transform(_, id) {
        if (id.endsWith('/studio/graph.tsx')) return 'export function Graph() { return null; }';
      },
    },
  ],
});
after(async () => {
  await vite.close();
  await window.happyDOM.close();
});

const tools = ['workflow_mark', 'workflow_start', 'catalog_save', 'arch_check'].map((name) => ({
  name,
  description: name,
  inputSchema: {},
}));
const task = { id: 'ui/check', goal: 'Review', done: 'Checked', skills: [] };
const catalog = {
  skills: [],
  tasks: [task],
  workflows: ['alpha', 'beta'].map((id) => ({
    id,
    description: id,
    steps: [{ name: 'review', tasks: [task.id] }],
  })),
};
const run = {
  id: 7,
  name: 'alpha',
  request: 'Saved request',
  marks: ['done'],
  items: [{ position: 1, stage: 'review', task, status: 'pending', note: '', lessons: [] }],
};
const reads = {
  '/api/catalog': catalog,
  '/api/runs': [{ id: run.id, name: run.name, status: 'pending' }],
  '/api/runs/7': run,
};
let write;
globalThis.fetch = async (request) => {
  const path = new URL(request.url).pathname;
  if (request.method !== 'GET') return write(path, await request.json());
  assert.ok(reads[path], path);
  return Response.json(reads[path]);
};

const { draftGuard, Navigation, useNavigationGuard } = await vite.ssrLoadModule('/src/route.ts');
const { Studio } = await vite.ssrLoadModule('/src/_components/studio/index.tsx');
const { Tools } = await vite.ssrLoadModule('/src/pages/tools/page.tsx');
const { NewTemplate } = await vite.ssrLoadModule('/src/pages/docs/_components/new-template.tsx');

function Page() {
  const { tool } = useParams();
  const guard = useNavigationGuard();
  let page;
  if (tool === 'studio')
    page = createElement(Studio, { guard: draftGuard, views: ['workflow', 'task', 'run'] });
  else if (tool === 'template') page = createElement(NewTemplate, { onCreated() {} });
  else page = createElement(Tools, { active: tool, tools: { data: tools }, onProjectChange() {} });
  return createElement(Navigation, { value: guard }, page);
}

const find = (selector) => document.querySelector(selector);
const button = (name) =>
  [...document.querySelectorAll('button')].find((b) => b.textContent === name);
const click = (name) => act(async () => button(name).click());
const unload = () => !window.dispatchEvent(new window.Event('beforeunload', { cancelable: true }));
const textarea = (index = 0) => document.querySelectorAll('textarea:not([aria-hidden])')[index];

function change(input, value, event = 'input') {
  return act(async () => {
    Object.getOwnPropertyDescriptor(Object.getPrototypeOf(input), 'value').set.call(input, value);
    input.dispatchEvent(new window.Event(event, { bubbles: true }));
  });
}

function select(value, index = 0) {
  return change(document.querySelectorAll('input[aria-hidden=true]')[index], value, 'change');
}

async function markdown(value) {
  for (let i = 0; i < 100 && !find('.cm-content'); i++)
    await act(async () => new Promise((resolve) => setTimeout(resolve, 10)));
  const view = EditorView.findFromDOM(find('.cm-content'));
  await act(async () => {
    view.dispatch({ changes: { from: 0, to: view.state.doc.length, insert: value } });
  });
}

async function mount(t, tool) {
  const state = { discard: false, prompts: 0 };
  globalThis.confirm = window.confirm = (message) => {
    if (message.startsWith('Save ')) return true;
    state.prompts++;
    return state.discard;
  };
  write = (path) => assert.fail(path);
  const router = createMemoryRouter([{ path: '/tools/:tool', Component: Page }], {
    initialEntries: ['/tools/' + tool],
  });
  const root = createRoot(document.body);
  t.after(async () => {
    await act(async () => root.unmount());
    router.dispose();
    assert.equal(unload(), false);
  });
  await act(async () => root.render(createElement(RouterProvider, { router })));
  state.leave = () => act(async () => router.navigate('/tools/arch_check'));
  return state;
}

test('run requests stay with their workflow through edits, saves, tabs and a failed start', async (t) => {
  const state = await mount(t, 'studio');
  await change(textarea(1), 'run alpha');
  await select('plan');
  await change(textarea(), 'edited');
  assert.equal(button('Start run'), undefined);
  await click('Reset');
  assert.equal(textarea(1).value, 'run alpha');
  await change(textarea(), 'edited');
  write = (_, body) => Response.json(body);
  await click('Save workflow');
  assert.equal(textarea(1).value, 'run alpha');
  await act(async () => document.querySelectorAll('button[aria-current]')[1].click());
  assert.equal(textarea(1).value, '');
  await click('runs');
  await click('workflows');
  assert.equal(textarea(1).value, 'run alpha');
  assert.equal(find('input[aria-hidden=true]').value, 'plan');
  assert.equal(unload(), true);
  await state.leave();
  assert.equal(state.prompts, 1);
  write = () => {
    throw new Error('start failed');
  };
  await click('Start run');
  assert.equal(textarea(1).value, 'run alpha');
  assert.equal(unload(), true);
  const start = t.mock.fn(() => Response.json(run));
  write = start;
  await click('Start run');
  assert.deepEqual(start.mock.calls[0].arguments, [
    '/api/run/start',
    { name: 'alpha', request: 'run alpha', mode: 'plan' },
  ]);
  assert.equal(unload(), false);
  await click('workflows');
  assert.equal(textarea(1).value, '');
});

test('filtering Tools keeps a progress note and a failed mark guards a pending departure', async (t) => {
  const state = await mount(t, 'workflow_mark');
  await select('7');
  await select('done', 1);
  await change(textarea(), 'evidence');
  await change(find('input[type=search]'), 'arch_check');
  await state.leave();
  assert.equal(state.prompts, 1);
  assert.equal(textarea().value, 'evidence');
  const pending = Promise.withResolvers();
  write = () => pending.promise;
  await click('Mark progress');
  await state.leave();
  await act(async () => pending.reject(new Error('failed mark')));
  assert.equal(state.prompts, 1);
  assert.equal(textarea().value, 'evidence');
  assert.match(document.body.textContent, /failed mark/);
  assert.equal(unload(), true);
  write = () => Response.json({ result: 'saved' });
  await click('Mark progress');
  assert.equal(unload(), false);
});

test('workflow_start retains requests across refresh and clears only the submitted workflow', async (t) => {
  await mount(t, 'workflow_start');
  await change(textarea(), 'request one');
  await select('alpha');
  await select('plan', 1);
  await click('Refresh');
  assert.equal(textarea().value, 'request one');
  await select('beta');
  assert.equal(textarea().value, '');
  await change(textarea(), 'request two');
  write = () => Response.json({ result: 'started' });
  await click('Start run');
  assert.equal(textarea().value, '');
  assert.equal(unload(), true);
  await select('alpha');
  assert.equal(textarea().value, 'request one');
  assert.equal(document.querySelectorAll('input[aria-hidden=true]')[1].value, 'plan');
  await change(textarea(), '');
  assert.equal(unload(), false);
});

test('an incomplete JSON definition guards navigation until reverted or explicitly discarded', async (t) => {
  const state = await mount(t, 'catalog_save');
  await select('raw');
  await change(textarea(), '{');
  await state.leave();
  assert.equal(textarea().value, '{');
  assert.equal(state.prompts, 1);
  await change(textarea(), '');
  assert.equal(unload(), false);
  await change(textarea(), '{');
  state.discard = true;
  await state.leave();
  assert.ok(button('Check project'));
  assert.equal(unload(), false);
});

test('saving a JSON definition leaves the Markdown draft protected until its own save succeeds', async (t) => {
  const state = await mount(t, 'catalog_save');
  await change(find('input[type=text]'), 'ui/write');
  await markdown('instructions');
  await select('raw');
  await change(textarea(), '{');
  await change(find('input[type=search]'), 'arch_check');
  await state.leave();
  assert.equal(state.prompts, 1);
  assert.equal(textarea().value, '{');
  await change(textarea(), '{"id":"ui/other","body":"second"}');
  write = () => Response.json({ result: 'saved' });
  await click('Save definition');
  assert.equal(unload(), true);
  await select('skill');
  assert.equal(find('input[type=text]').value, 'ui/write');
  assert.equal(find('.cm-content').textContent, 'instructions');
  write = () => {
    throw new Error('save failed');
  };
  await click('Save definition');
  assert.equal(unload(), true);
  assert.match(document.body.textContent, /save failed/);
  const pending = Promise.withResolvers();
  write = () => pending.promise;
  await click('Save definition');
  await state.leave();
  assert.ok(button('Save definition'));
  await act(async () => pending.resolve(Response.json({ result: 'saved' })));
  assert.equal(unload(), false);
  assert.ok(button('Check project'));
});

const escape = () =>
  act(async () => {
    find('dialog').dispatchEvent(new window.Event('cancel', { cancelable: true }));
  });

test('template Escape, Cancel and navigation respect metadata, starter text and reverted inputs', async (t) => {
  const state = await mount(t, 'template');
  await click('New template');
  await change(find('input[name=limit]'), '500');
  assert.equal(unload(), true);
  await escape();
  assert.equal(find('dialog').open, true);
  assert.equal(find('input[name=limit]').value, '500');
  await change(find('input[name=limit]'), '100000');
  assert.equal(unload(), false);
  await markdown('starter');
  await click('Cancel');
  await state.leave();
  assert.equal(state.prompts, 3);
  assert.equal(find('.cm-content').textContent, 'starter');
  state.discard = true;
  await escape();
  assert.equal(find('dialog').open, false);
  assert.equal(unload(), false);
  await click('New template');
  await escape();
  assert.equal(state.prompts, 4);
});

test('template creation blocks Escape, preserves failure and follows navigation after success', async (t) => {
  const state = await mount(t, 'template');
  await click('New template');
  await change(find('input[name=id]'), 'release');
  await change(find('input[name=purpose]'), 'Release plan');
  const pending = Promise.withResolvers();
  write = () => pending.promise;
  await click('Create template');
  await escape();
  await state.leave();
  assert.equal(find('dialog').open, true);
  assert.equal(state.prompts, 0);
  await act(async () => pending.reject(new Error('create failed')));
  assert.equal(find('input[name=purpose]').value, 'Release plan');
  assert.equal(unload(), true);
  const retry = Promise.withResolvers();
  write = () => retry.promise;
  await click('Create template');
  await state.leave();
  await act(async () => retry.resolve(Response.json({ id: 'release' })));
  assert.ok(button('Check project'));
  assert.equal(unload(), false);
});
