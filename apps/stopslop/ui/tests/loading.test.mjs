import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { Window } from 'happy-dom';
import { act, createElement } from 'react';
import { runnerImport } from 'vite';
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
  'FormData',
  'getComputedStyle',
  'ResizeObserver',
  'requestAnimationFrame',
  'cancelAnimationFrame',
])
  globalThis[key] = window[key];
globalThis.Request = class extends Request {
  constructor(input, options) {
    super(typeof input === 'string' ? new URL(input, window.location.href) : input, options);
  }
};
after(() => window.happyDOM.close());

const { createRoot } = await import('react-dom/client');
const config = { resolve: { alias: { '@': process.cwd() + '/src' } } };

function mount(t, Component) {
  const root = createRoot(document.body);
  t.after(() => act(async () => root.unmount()));
  return (props) => act(async () => root.render(createElement(Component, props)));
}

function loading(label, container = document) {
  const messages = [...container.querySelectorAll('[role="status"]')];
  assert.deepEqual(
    messages.map((node) => node.textContent),
    label ? [label] : [],
  );
  if (!label) return;
  const [status] = messages;
  assert.equal(status.closest('[inert], [aria-hidden="true"], [aria-busy="true"]'), null);
  assert.ok(status.querySelector('[aria-hidden="true"] svg'));
  assert.equal(status.querySelector('[role="progressbar"]:not([aria-hidden="true"])'), null);
}

function requests(t) {
  const calls = [];
  t.mock.method(globalThis, 'fetch', (request) => {
    const response = Promise.withResolvers();
    calls.push({ ...response, request });
    return response.promise;
  });
  return calls;
}

const click = (name) =>
  act(async () =>
    [...document.querySelectorAll('button')].find((button) => button.textContent === name).click(),
  );

test('an empty error is a failure with a retry action, never an endless spinner', async (t) => {
  const { module } = await runnerImport('./src/_components/status.tsx', config);
  const render = mount(t, module.Status);
  const retry = t.mock.fn();
  await render({ label: 'Loading data…', retry });
  loading('Loading data…');
  await render({ error: '', retry });
  loading();
  assert.match(document.querySelector('[role="alert"]').textContent, /Unable to load data/);
  await click('Retry');
  assert.equal(retry.mock.calls.length, 1);
});

test('Layers waits for its project map without announcing an empty error', async (t) => {
  const { module } = await runnerImport('./src/pages/layers/page.tsx', config);
  const render = mount(t, module.LayersPage);
  const onReload = t.mock.fn();
  const props = { address: '', skipped: [], problems: null, onReload };
  await render({ ...props, map: {} });
  loading('Loading layers…');
  assert.ok(!document.querySelector('[role=alert]'));
  await render({ ...props, map: { error: 'Map failed' }, problemError: 'Check failed' });
  loading();
  assert.match(document.querySelector('[role=alert]').textContent, /Map failed Check failed/);
  await click('Retry');
  assert.equal(onReload.mock.calls.length, 1);
});

test('overview loads activity independently of checks and has no map dependency', async (t) => {
  const calls = requests(t);
  const { module } = await runnerImport('./src/pages/overview/page.tsx', config);
  const render = mount(t, module.Overview);
  const props = { arch: { data: { spec: 'project', locked: true } }, problems: {}, skipped: [] };
  await render(props);
  const list = document.querySelector('[aria-labelledby="latest-issues"]');
  loading('Checking issues…', list);
  assert.equal(calls.length, 1);
  const activity = new URL(calls[0].request.url);
  assert.equal(activity.pathname, '/api/logs');
  assert.deepEqual(Object.fromEntries(activity.searchParams), { target: 'activity', limit: '15' });
  await act(async () => {
    calls[0].resolve(Response.json({ logs: [], next_cursor: null }));
    await new Promise((resolve) => window.setTimeout(resolve, 0));
  });
  assert.match(document.body.textContent, /No activity yet/);
  await render({ ...props, problems: { error: 'offline' } });
  assert.match(list.querySelector('[role=alert]').textContent, /offline/);
  await render({ ...props, problems: { data: [] } });
  loading();
  assert.match(list.textContent, /No issues found/);
  await render({ ...props, arch: { data: { spec: '', locked: false } } });
  assert.match(list.textContent, /No (?:\.stopslop\/)?stopslop\.spec/);
});

test('a search takes over from the initial outline and ignores its late failure', async (t) => {
  const calls = requests(t);
  const { module } = await runnerImport('./src/pages/tools/_components/explorer/index.tsx', config);
  const render = mount(t, module.Explorer);
  await render({ mode: 'code_search' });
  await act(async () => new Promise((resolve) => window.setTimeout(resolve, 0)));
  assert.equal(calls.length, 1);
  loading('Loading files…');
  const input = document.querySelector('[name="query"]');
  input.value = 'main';
  await act(async () => input.form.requestSubmit());
  loading('Searching code…');
  await act(async () => calls[0].reject(new Error('late')));
  loading('Searching code…');
  await act(async () => calls[1].resolve(Response.json({ files: [] })));
  loading();
  assert.match(document.body.textContent, /No results/);
  await click('Browse files');
  loading('Loading files…');
  assert.doesNotMatch(document.body.textContent, /No results/);
  await act(async () => calls[2].reject(new Error('offline')));
  loading();
  assert.match(document.querySelector('[role="alert"]').textContent, /offline/);
  assert.doesNotMatch(document.body.textContent, /No results/);
});

test('tool submission announces one accessible status and clears it on failure', async (t) => {
  const calls = requests(t);
  const { module } = await runnerImport('./src/pages/tools/_components/actions/index.tsx', config);
  const render = mount(t, module.Actions);
  await render({ tool: { name: 'arch_check', description: 'Check' } });
  await click('Check project');
  loading('Checking project…');
  assert.ok(document.querySelector('[inert]'));
  await act(async () => calls[0].reject(new Error('unavailable')));
  loading();
  assert.equal(document.querySelector('[inert]'), null);
  assert.match(document.querySelector('[role="alert"]').textContent, /unavailable/);
  await click('Check project');
  loading('Checking project…');
  assert.equal(document.querySelector('[role="alert"]'), null);
  await act(async () => calls[1].resolve(Response.json({ result: 'All clear' })));
  loading();
  assert.match(document.body.textContent, /All clear/);
});

test('Studio exposes saving outside inert controls and keeps a failed draft', async (t) => {
  const calls = requests(t);
  const vite = await studio();
  const module = await vite.ssrLoadModule('/src/_components/studio/index.tsx');
  await vite.ssrLoadModule('/src/_components/markdown/editor.tsx');
  const render = mount(t, module.Studio);
  const nextRead = () => act(async () => new Promise((resolve) => window.setTimeout(resolve, 0)));
  await render({ views: ['task'] });
  await nextRead();
  loading('Loading catalog…');
  await act(async () => calls[0].reject(new Error('unavailable')));
  loading();
  await click('Retry');
  loading('Loading catalog…');
  await nextRead();
  const task = {
    id: 'ui/check',
    description: 'old',
    instructions: 'Trace callers',
    when: 'Public API changes',
    done: '- **Deliverable** A caller list.\n- **Check** Each caller has a file and line.',
    example:
      '- **Input** `src/save.ts` exports save.\n- **Action** Trace the callers of save.\n- **Result** The only caller is `src/menu.ts:12`.',
    skills: [],
    outputs: { callers: { type: 'annotations', description: 'Source references' } },
  };
  const catalog = {
    tasks: [task],
    skills: [],
    workflows: [],
    origins: { 'task/ui/check': 'builtin' },
  };
  await act(async () => calls[1].resolve(Response.json(catalog)));
  const description = document.querySelector('textarea');
  await act(async () => {
    Object.getOwnPropertyDescriptor(window.HTMLTextAreaElement.prototype, 'value').set.call(
      description,
      'draft',
    );
    description.dispatchEvent(new window.Event('input', { bubbles: true }));
  });
  await click('Save override');
  loading('Updating catalog…');
  assert.equal(calls[2].request.method, 'PUT');
  assert.equal(new URL(calls[2].request.url).pathname, '/api/catalog/task/ui%2Fcheck');
  const draft = { ...task, description: 'draft' };
  assert.deepEqual(await calls[2].request.json(), draft);
  assert.ok(description.closest('[inert]'));
  await act(async () => calls[2].reject(new Error('conflict')));
  loading();
  assert.equal(document.querySelector('textarea').value, 'draft');
  assert.equal(description.closest('[inert]'), null);
  assert.match(document.querySelector('[role="alert"]').textContent, /conflict/);
  await click('Save override');
  loading('Updating catalog…');
  assert.deepEqual(await calls[3].request.json(), draft);
  await act(async () => calls[3].resolve(Response.json(draft)));
  await nextRead();
  loading('Loading catalog…');
  assert.equal(new URL(calls[4].request.url).pathname, '/api/catalog');
  await act(async () =>
    calls[4].resolve(
      Response.json({ ...catalog, tasks: [draft], origins: { 'task/ui/check': 'override' } }),
    ),
  );
  loading();
  assert.equal(document.querySelector('textarea').value, 'draft');
  assert.match(document.body.textContent, /Reset to built-in/);
  assert.doesNotMatch(document.body.textContent, /Discard edits|conflict/);
});
