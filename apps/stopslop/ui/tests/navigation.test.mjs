import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { setImmediate } from 'node:timers/promises';
import { Window } from 'happy-dom';
import { act, createElement, StrictMode } from 'react';
import { studio } from './studio.mjs';

const window = new Window({ url: 'http://localhost/#/skills' });
const { document, location, history } = window;
Object.assign(globalThis, { window, document, location, IS_REACT_ACT_ENVIRONMENT: true });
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
    super(typeof input === 'string' ? new URL(input, location.href) : input, options);
  }
};
const { createRoot } = await import('react-dom/client');
const { EditorView } = await import('@codemirror/view');
const vite = await studio();
after(() => window.happyDOM.close());

const documents = ['first', 'sdk/guide'].map((id) => ({
  id,
  body: 'saved ' + id,
  template: 'note',
  location: '.',
  files: [],
  folders: [],
  changed: [],
  stale: false,
  revision: '1',
}));
const task = {
  id: 'ui/check',
  description: 'saved task',
  goal: 'Check',
  example: 'Open Help and press Escape. The dialog closes.',
  when: 'Before saving',
  done: 'Checked',
  delegate: false,
  skills: [],
};
const catalog = {
  skills: [{ id: 'ui/edit', body: 'saved skill' }],
  tasks: [task],
  workflows: ['alpha', 'beta'].map((id) => ({
    id,
    description: 'saved ' + id,
    steps: [{ name: 'edit', tasks: [task.id] }],
  })),
};
const resources = {
  '/api/architecture': { spec: '', locked: false },
  '/api/catalog': catalog,
  '/api/annotations': { annotations: [] },
  '/api/templates': [
    { id: 'note', starter: '', max_chars: 1000, sections: [], min_files: 0, max_files: 10 },
  ],
  '/api/docs': { documents, folders: [] },
  '/api/tools': ['arch_check', 'docs_read', 'docs_save'].map((name) => ({
    name,
    description: name,
    inputSchema: {},
  })),
  '/api/runs': [{ id: 3, name: 'alpha', status: 'pending' }],
  '/api/runs/3': {
    id: 3,
    name: 'alpha',
    request: 'selected run',
    marks: ['done'],
    items: [{ position: 1, stage: 'edit', status: 'pending', task, note: '', lessons: [] }],
  },
};

const transport = { write: null, requests: [] };
globalThis.fetch = async (request) => {
  if (request.method === 'PUT') return transport.write.promise;
  const path = decodeURIComponent(new URL(request.url).pathname);
  transport.requests.push(path);
  const data = (await resources[path]) ?? documents.find((doc) => path === '/api/docs/' + doc.id);
  assert.ok(data, path);
  return Response.json(data);
};
const { Root } = await vite.ssrLoadModule('/src/root.tsx');

const find = (selector) => document.querySelector(selector);
const button = (name) =>
  [...document.querySelectorAll('button')].find((b) => b.textContent === name);
const click = (name) => act(async () => button(name).click());
const sidebar = (name) => act(async () => find('nav a[title="' + name + '"]').click());
const editor = () => find('.cm-content');
const description = () => find('textarea');
const unload = () => !window.dispatchEvent(new window.Event('beforeunload', { cancelable: true }));
const traverse = (delta) => act(async () => history.go(delta));

async function until(check) {
  for (let i = 0; i < 100 && !check(); i++)
    await act(async () => new Promise((resolve) => setTimeout(resolve, 10)));
  assert.ok(check(), location.hash + ' ' + document.body.textContent.slice(-300));
}

function change(input, value) {
  return act(async () => {
    Object.getOwnPropertyDescriptor(Object.getPrototypeOf(input), 'value').set.call(input, value);
    input.dispatchEvent(new window.Event('input', { bubbles: true }));
  });
}

function editMarkdown() {
  return act(async () => {
    EditorView.findFromDOM(editor()).dispatch({ changes: { from: 0, insert: 'draft ' } });
  });
}

// A browser-created hash entry fires popstate without a router history index.
function visit(hash, replace = false) {
  return act(async () => {
    if (replace) history.replaceState(null, '', hash);
    else history.pushState(null, '', hash);
    window.dispatchEvent(new window.PopStateEvent('popstate', { state: null }));
  });
}

async function mount(t, hash) {
  const state = { accept: false, prompts: 0, write: Promise.withResolvers() };
  globalThis.confirm = window.confirm = () => {
    state.prompts++;
    return state.accept;
  };
  transport.write = state.write;
  const root = createRoot(document.body);
  t.after(async () => {
    await act(async () => root.unmount());
    assert.equal(unload(), false);
  });
  await act(async () => root.render(createElement(StrictMode, null, createElement(Root))));
  await visit(hash);
  return state;
}

test('starting with a cleared browser entry still opens the page and tracks later navigation', async (t) => {
  // The browser can clear state between hash router initialization and the first layout.
  history.replaceState(null, '');
  const state = await mount(t, '#/docs/first');
  await until(() => editor()?.textContent === 'saved first');
  assert.ok(Number.isSafeInteger(history.state?.idx));
  await editMarkdown();
  await sidebar('Skills');
  assert.equal(state.prompts, 1);
  assert.equal(location.hash, '#/docs/documents/first');
  assert.equal(editor().textContent, 'draft saved first');
});

test('Docs keeps the exact editor on Cancel and prompts once per discarded selection', async (t) => {
  const state = await mount(t, '#/docs');
  await until(editor);
  assert.equal(location.hash, '#/docs/documents/first');
  assert.equal(unload(), false);
  const original = editor();
  assert.match(document.body.textContent, /2 words/);
  await editMarkdown();
  assert.match(document.body.textContent, /3 words/);
  await sidebar('Skills');
  assert.equal(state.prompts, 1);
  assert.equal(location.hash, '#/docs/documents/first');
  assert.ok(editor() === original);
  assert.equal(editor().textContent, 'draft saved first');
  assert.equal(unload(), true);
  state.accept = true;
  const length = history.length;
  await click('sdk/guide');
  await until(() => editor()?.textContent === 'saved sdk/guide');
  assert.equal(state.prompts, 2);
  assert.equal(location.hash, '#/docs/documents/sdk/guide');
  assert.equal(history.length, length);
  await editMarkdown();
  await visit('#/docs/first');
  await until(() => editor()?.textContent === 'saved first');
  assert.equal(state.prompts, 3);
  assert.equal(unload(), false);
});

const toolGroup = (name) => find('nav button[aria-label="Tools for ' + name + '"]');
const toggleTools = (name) => act(async () => toolGroup(name).click());
const selectTool = (name) => act(async () => find('a[href="#/tools/' + name + '"]').click());

test('browsing tool groups preserves a document draft until an explicit departure', async (t) => {
  const state = await mount(t, '#/tools/docs_save');
  await until(editor);
  await click('sdk/guide');
  await until(() => editor()?.textContent === 'saved sdk/guide');
  await editMarkdown();
  const original = editor();
  assert.equal(toolGroup('documents').getAttribute('aria-expanded'), 'true');
  await toggleTools('architecture');
  assert.equal(toolGroup('documents').getAttribute('aria-expanded'), 'false');
  assert.equal(toolGroup('architecture').getAttribute('aria-expanded'), 'true');
  assert.equal(find('nav a[href="#/tools/arch_check"]').textContent, 'Run checks');
  assert.equal(find('nav a[aria-current=page]').textContent, 'Save document');
  await toggleTools('documents');
  await selectTool('docs_save');
  assert.equal(unload(), true);
  assert.equal(state.prompts, 0);
  await selectTool('docs_read');
  assert.equal(state.prompts, 1);
  assert.equal(location.hash, '#/tools/docs_save');
  assert.ok(editor() === original);
  assert.equal(editor().textContent, 'draft saved sdk/guide');
  assert.equal(find('.docs-bar strong').textContent, 'sdk/guide');
  state.accept = true;
  await selectTool('docs_read');
  assert.equal(state.prompts, 2);
  assert.equal(location.hash, '#/tools/docs_read');
  assert.equal(unload(), false);
});

test('a pending document save keeps the draft and error when tool navigation fails', async (t) => {
  const state = await mount(t, '#/tools/arch_check');
  await until(() => button('Check project'));
  await toggleTools('documents');
  await selectTool('docs_save');
  await until(editor);
  await editMarkdown();
  const original = editor();
  await click('Save document');
  await toggleTools('architecture');
  await selectTool('arch_check');
  await act(async () => state.write.reject(new Error('write failed')));
  assert.equal(location.hash, '#/tools/docs_save');
  assert.equal(state.prompts, 0);
  assert.ok(editor() === original);
  assert.equal(editor().textContent, 'draft saved first');
  assert.match(find('[role="alert"]').textContent, /write failed/);
  assert.equal(unload(), true);
  await selectTool('arch_check');
  assert.equal(state.prompts, 1);
  assert.ok(editor() === original);
  assert.match(find('[role="alert"]').textContent, /write failed/);
  state.accept = true;
  await selectTool('arch_check');
  assert.equal(find('h3').textContent, 'arch_check');
  assert.equal(unload(), false);
});

test('Back and Forward restore the tool and its group after discarding a draft', async (t) => {
  const state = await mount(t, '#/tools/arch_check');
  await until(() => button('Check project'));
  await toggleTools('documents');
  await selectTool('docs_save');
  await until(editor);
  await editMarkdown();
  state.accept = true;
  await selectTool('docs_read');
  await traverse(-1);
  await until(() => editor()?.textContent === 'saved first');
  assert.equal(location.hash, '#/tools/docs_save');
  await traverse(-1);
  assert.equal(location.hash, '#/tools/arch_check');
  assert.equal(toolGroup('architecture').getAttribute('aria-expanded'), 'true');
  assert.equal(find('h3').textContent, 'arch_check');
  await traverse(1);
  assert.equal(location.hash, '#/tools/docs_save');
  assert.equal(toolGroup('documents').getAttribute('aria-expanded'), 'true');
  assert.equal(state.prompts, 1);
});

test('Skills restores the history position on canceled Back and Forward', async (t) => {
  const state = await mount(t, '#/docs/first');
  await until(editor);
  await sidebar('Workflows');
  await until(description);
  await sidebar('Skills');
  await until(editor);
  await sidebar('Documents');
  await until(() => editor()?.textContent === 'saved first');
  await traverse(-1);
  await until(() => editor()?.textContent === 'saved skill');
  const original = editor();
  const length = history.length;
  await editMarkdown();
  await traverse(-2);
  assert.equal(state.prompts, 1);
  assert.equal(location.hash, '#/skills/ui/edit');
  await traverse(1);
  assert.equal(state.prompts, 2);
  assert.equal(history.length, length);
  assert.equal(location.hash, '#/skills/ui/edit');
  assert.ok(editor() === original);
  assert.equal(editor().textContent, 'draft saved skill');
  state.accept = true;
  await traverse(-1);
  await until(description);
  assert.equal(state.prompts, 3);
  assert.equal(location.hash, '#/workflows/alpha');
  await traverse(1);
  await until(() => editor()?.textContent === 'saved skill');
  assert.equal(state.prompts, 3);
});

test('accepting Back to an earlier Skills entry discards the current draft', async (t) => {
  const state = await mount(t, '#/skills');
  await until(editor);
  await sidebar('Documents');
  await until(() => editor()?.textContent === 'saved first');
  await sidebar('Skills');
  await until(() => editor()?.textContent === 'saved skill');
  await editMarkdown();
  state.accept = true;
  await traverse(-2);
  assert.equal(state.prompts, 1);
  assert.equal(location.hash, '#/skills/ui/edit');
  assert.equal(unload(), false);
  await until(() => editor()?.textContent === 'saved skill');
});

test('workflow arguments, internal replacements and direct hashes keep distinct sessions', async (t) => {
  const state = await mount(t, '#/workflows/alpha');
  await until(description);
  await change(description(), 'edited');
  await sidebar('Documents');
  assert.equal(state.prompts, 1);
  assert.equal(description().value, 'edited');
  assert.equal(unload(), true);
  state.accept = true;
  await act(async () =>
    [...document.querySelectorAll('button')]
      .find((b) => b.firstChild?.textContent === 'beta')
      .click(),
  );
  assert.equal(location.hash, '#/workflows/beta');
  assert.equal(state.prompts, 2);
  await change(description(), 'edited beta');
  const original = description();
  state.accept = false;
  await visit('#/workflows/alpha');
  assert.equal(state.prompts, 3);
  assert.equal(location.hash, '#/workflows/beta');
  assert.ok(description() === original);
  assert.equal(description().value, 'edited beta');
  state.accept = true;
  await traverse(1);
  await until(() => description()?.value === 'saved alpha');
  assert.equal(state.prompts, 4);
  await change(description(), 'unsaved');
  await click('Reset');
  assert.equal(unload(), false);
  await visit('#/workflows/run:3');
  await until(() => document.body.textContent.includes('selected run'));
  assert.equal(location.hash, '#/workflows/runs/3');
  assert.equal(state.prompts, 4);
});

test('replacing a hash in place cancels without reloading or adding a history entry', async (t) => {
  Object.defineProperty(window, 'navigation', {
    value: { currentEntry: { index: history.length } },
    configurable: true,
  });
  t.after(() => {
    delete window.navigation;
  });
  const state = await mount(t, '#/workflows/alpha');
  await until(() => description()?.value === 'saved alpha');
  await change(description(), 'edited alpha');
  const length = history.length;
  await visit('#/workflows/beta', true);
  assert.equal(location.hash, '#/workflows/alpha');
  assert.equal(description().value, 'edited alpha');
  assert.equal(state.prompts, 1);
  state.accept = true;
  await visit('#/workflows/beta', true);
  await until(() => description()?.value === 'saved beta');
  assert.equal(location.hash, '#/workflows/beta');
  assert.equal(history.length, length);
  assert.equal(state.prompts, 2);
});

test('the suggested package review links once and respects unsaved run notes', async (t) => {
  const completed = { id: 4, name: 'beta', status: 'complete' };
  resources['/api/runs'].push(completed);
  resources['/api/runs/4'] = { ...completed, items: [], marks: [], next_workflow: 'packages' };
  catalog.workflows.push({ id: 'packages', description: 'Package review', steps: [] });
  t.after(() => {
    resources['/api/runs'].pop();
    delete resources['/api/runs/4'];
    catalog.workflows.pop();
  });
  const state = await mount(t, '#/workflows/run:3');
  await until(description);
  const selector = 'a[href="#/workflows/packages"]';
  assert.equal(find(selector), null);
  await change(description(), 'draft evidence');
  await click('#4 · betaComplete');
  await until(() => find(selector));
  assert.equal(document.querySelectorAll(selector).length, 1);
  const review = find(selector);
  assert.equal(review.textContent, 'Review reusable code');
  assert.equal(review.previousElementSibling.textContent, 'Run annotations');
  await visit(review.getAttribute('href'));
  assert.equal(state.prompts, 1);
  assert.equal(location.hash, '#/workflows/runs/4');
  await click('#3 · alphapending');
  await until(() => description()?.value === 'draft evidence');
  state.accept = true;
  await visit('#/workflows/packages');
  await until(() => description()?.value === 'Package review');
  assert.equal(state.prompts, 2);
});

test('local workflow links retain run notes and guard task drafts on departure', async (t) => {
  const state = await mount(t, '#/workflows/run:3');
  await until(description);
  await change(description(), 'evidence');
  await sidebar('Tasks');
  assert.equal(find('nav a[aria-current=page]').textContent, 'Tasks');
  assert.equal(location.hash, '#/workflows/tasks/ui/check');
  assert.equal(description().value, 'saved task');
  assert.equal(state.prompts, 0);
  await change(description(), 'in progress');
  await sidebar('Skills');
  assert.equal(state.prompts, 1);
  assert.equal(description().value, 'in progress');
  await click('Reset');
  await sidebar('Runs');
  await until(() => description()?.value === 'evidence');
  assert.equal(find('nav a[aria-current=page]').textContent, 'Runs');
  assert.equal(state.prompts, 1);
  await sidebar('Skills');
  assert.equal(state.prompts, 2);
  assert.equal(description().value, 'evidence');
  assert.equal(unload(), true);
  await change(description(), '');
  assert.equal(unload(), false);
});

test('a pending skill save holds navigation and a failure preserves the draft and error', async (t) => {
  const state = await mount(t, '#/skills');
  await until(editor);
  await editMarkdown();
  const original = editor();
  await sidebar('Skills');
  assert.equal(state.prompts, 0);
  assert.ok(editor() === original);
  await click('Save skill');
  await sidebar('Documents');
  assert.equal(location.hash, '#/skills/ui/edit');
  assert.equal(unload(), true);
  assert.equal(state.prompts, 0);
  await act(async () => state.write.reject(new Error('write failed')));
  assert.match(find('[role="alert"]').textContent, /write failed/);
  assert.equal(state.prompts, 0);
  await sidebar('Documents');
  assert.equal(state.prompts, 1);
  assert.ok(editor() === original);
  assert.equal(editor().textContent, 'draft saved skill');
  assert.match(find('[role="alert"]').textContent, /write failed/);
  state.accept = true;
  await sidebar('Documents');
  await until(() => editor()?.textContent === 'saved first');
  assert.equal(state.prompts, 2);
  assert.equal(unload(), false);
});

test('Back racing a failed skill save keeps the draft without asking to discard it', async (t) => {
  const state = await mount(t, '#/docs/first');
  await until(editor);
  await sidebar('Skills');
  await until(() => editor()?.textContent === 'saved skill');
  await editMarkdown();
  await click('Save skill');
  await act(async () => {
    history.back();
    state.write.reject(new Error('write failed'));
    await setImmediate();
  });
  assert.equal(state.prompts, 0);
  assert.equal(location.hash, '#/skills/ui/edit');
  assert.equal(editor().textContent, 'draft saved skill');
  assert.match(find('[role="alert"]').textContent, /write failed/);
  assert.equal(unload(), true);
});

const newDocument = { ...documents[0], id: 'sdk/new', body: 'draft ' };
resources['/api/docs/sdk/new'] = newDocument;

async function draftDocument() {
  await click('+ New document');
  await click('note');
  await change(find('.docs-meta input'), newDocument.id);
  await editMarkdown();
}

test('a new document save finishes before following the requested destination', async (t) => {
  const state = await mount(t, '#/docs/first');
  await until(editor);
  await draftDocument();
  await sidebar('Documents');
  assert.equal(state.prompts, 0);
  assert.equal(find('.docs-meta input').value, newDocument.id);
  await click('Save document');
  await sidebar('Workflows');
  assert.equal(location.hash, '#/docs');
  assert.equal(unload(), true);
  await act(async () => state.write.resolve(Response.json(newDocument)));
  await until(description);
  assert.equal(location.hash, '#/workflows/alpha');
  assert.equal(state.prompts, 0);
  assert.equal(unload(), false);
  await traverse(-1);
  await until(editor);
  assert.equal(location.hash, '#/docs/documents/sdk/new');
  assert.equal(editor().textContent, newDocument.body);
});

test('Back wins when a new document save finishes before the blocked render', async (t) => {
  const state = await mount(t, '#/skills');
  await until(editor);
  await sidebar('Documents');
  await until(() => editor()?.textContent === 'saved first');
  await draftDocument();
  await click('Save document');
  await act(async () => {
    history.back();
    state.write.resolve(Response.json(newDocument));
    await setImmediate();
  });
  assert.equal(state.prompts, 0);
  assert.equal(unload(), false);
  assert.equal(location.hash, '#/skills/ui/edit');
  await until(() => editor()?.textContent === 'saved skill');
  await traverse(1);
  await until(editor);
  assert.equal(location.hash, '#/docs/documents/sdk/new');
  assert.equal(editor().textContent, newDocument.body);
});

test('a stale document write cancels a pending Back and protects the conflict', async (t) => {
  const state = await mount(t, '#/skills');
  await until(editor);
  await sidebar('Documents');
  await until(() => editor()?.textContent === 'saved first');
  const original = editor();
  await editMarkdown();
  await click('Save document');
  await traverse(-1);
  assert.equal(location.hash, '#/docs/documents/first');
  const conflict = {
    kind: 'aborted',
    message: 'revision changed',
    reason: 'stale_revision',
    details: { metadata: { id: 'first' } },
  };
  await act(async () => state.write.resolve(Response.json(conflict, { status: 409 })));
  assert.ok(button('Keep editing my draft'));
  assert.equal(state.prompts, 0);
  await traverse(-1);
  assert.equal(state.prompts, 1);
  assert.ok(editor() === original);
  assert.equal(editor().textContent, 'draft saved first');
  assert.ok(button('Keep editing my draft'));
  assert.equal(unload(), true);
  state.accept = true;
  await click('Discard draft');
  assert.equal(unload(), false);
  await traverse(-1);
  await until(() => editor()?.textContent === 'saved skill');
  assert.equal(state.prompts, 2);
});

test('a hash with copied history state cannot reload or replace a dirty page', async (t) => {
  const state = await mount(t, '#/workflows/alpha');
  await until(description);
  await change(description(), 'draft');
  const original = description();
  const go = history.go.bind(history);
  t.mock.method(history, 'go', (delta) => {
    assert.ok(delta, 'a zero-distance traversal would reload the app');
    go(delta);
  });
  await act(async () => {
    location.hash = '#src%2Fmain.rs';
    window.dispatchEvent(new window.PopStateEvent('popstate', { state: history.state }));
  });
  assert.equal(location.hash, '#/workflows/alpha');
  assert.equal(state.prompts, 1);
  assert.ok(description() === original);
  state.accept = true;
  await traverse(1);
  await until(() => find('.viewport[aria-label="Layers"]'));
  assert.equal(state.prompts, 2);
  assert.equal(location.hash, '#src%2Fmain.rs');
  await sidebar('Rules');
  await until(() => document.body.textContent.includes('No stopslop.spec found in this project'));
  await sidebar('Issues');
  await until(() => find('h2')?.textContent === 'Issues');
});

test('a delayed Back restoration keeps later workflow selections in sync', async (t) => {
  const state = await mount(t, '#/skills');
  await until(editor);
  await sidebar('Workflows');
  await until(description);
  await change(description(), 'edited alpha');
  const original = description();
  const restore = t.mock.method(history, 'go', () => {});
  await act(async () => history.back());
  assert.equal(state.prompts, 1);
  assert.ok(description() === original);
  assert.deepEqual(restore.mock.calls[0].arguments, [1]);
  restore.mock.restore();
  await traverse(1);
  assert.equal(location.hash, '#/workflows/alpha');
  assert.equal(description().value, 'edited alpha');
  state.accept = true;
  await sidebar('Tasks');
  assert.equal(state.prompts, 2);
  assert.equal(description().value, 'saved task');
  assert.equal(location.hash, '#/workflows/tasks/ui/check');
});

for (const [steps, hash] of [
  [1, '#/skills/ui/edit'],
  [2, '#/workflows/alpha'],
]) {
  test(`a selection during cancelled Back to ${hash} replaces only the restored entry`, async (t) => {
    const state = await mount(t, '#/workflows/alpha');
    await until(description);
    await sidebar('Skills');
    await until(editor);
    await sidebar('Workflows');
    await until(description);
    await change(description(), 'draft');
    const go = history.go.bind(history);
    const restore = t.mock.method(history, 'go', () => {});
    await act(async () => go(-steps));
    assert.deepEqual(restore.mock.calls[0].arguments, [steps]);
    assert.equal(state.prompts, 1);
    state.accept = true;
    await sidebar('Tasks');
    assert.equal(state.prompts, 2);
    assert.equal(description().value, 'saved task');
    assert.equal(location.hash, hash);
    restore.mock.restore();
    await traverse(steps);
    assert.equal(location.hash, '#/workflows/tasks/ui/check');
    await traverse(-steps);
    assert.equal(location.hash, hash);
  });
}

test('reselecting Docs during a save keeps the new document address', async (t) => {
  const state = await mount(t, '#/docs/first');
  await until(editor);
  await draftDocument();
  await click('Save document');
  await sidebar('Documents');
  assert.equal(unload(), true);
  await act(async () => state.write.resolve(Response.json(newDocument)));
  await until(() => find('.docs-bar strong')?.textContent === newDocument.id);
  assert.equal(state.prompts, 0);
  assert.equal(unload(), false);
  assert.equal(location.hash, '#/docs/documents/sdk/new');
});

test('a native replacement without the Navigation API leaves a cancelled draft in place', async (t) => {
  const state = await mount(t, '#/skills');
  await until(editor);
  await sidebar('Documents');
  await until(() => editor()?.textContent === 'saved first');
  await sidebar('Skills');
  await until(() => editor()?.textContent === 'saved skill');
  await traverse(-2);
  await sidebar('Workflows');
  await until(description);
  await change(description(), 'draft');
  const length = history.length;
  await visit('#/workflows/beta', true);
  assert.equal(state.prompts, 1);
  assert.equal(location.hash, '#/workflows/alpha');
  assert.equal(description().value, 'draft');
  state.accept = true;
  await visit('#/workflows/beta', true);
  await until(() => description()?.value === 'saved beta');
  assert.equal(location.hash, '#/workflows/beta');
  assert.equal(history.length, length);
  assert.equal(state.prompts, 2);
  await traverse(-1);
  assert.equal(location.hash, '#/skills/ui/edit');
});

test('a new hash after Back can replace a forward entry without growing history', async (t) => {
  const state = await mount(t, '#/workflows/alpha');
  await until(description);
  await sidebar('Skills');
  await until(editor);
  await traverse(-1);
  await until(description);
  await change(description(), 'draft');
  const length = history.length;
  await visit('#/docs/sdk%2Fguide');
  assert.equal(history.length, length);
  assert.equal(location.hash, '#/workflows/alpha');
  assert.equal(description().value, 'draft');
  state.accept = true;
  await traverse(1);
  await until(() => editor()?.textContent === 'saved sdk/guide');
  assert.equal(state.prompts, 2);
});

test('cancelling a replacement after Back restores the workflow and its history index', async (t) => {
  const state = await mount(t, '#/docs/first');
  await until(() => editor()?.textContent === 'saved first');
  await sidebar('Workflows');
  await until(description);
  await sidebar('Skills');
  await until(editor);
  await traverse(-1);
  await until(description);
  await change(description(), 'draft alpha');
  const original = description();
  const index = history.state.idx;
  // Native replaceState leaves the forward history in place. Simulate that length
  // because happy-dom drops forward entries when replacing the current one.
  const length = history.length;
  const count = t.mock.getter(history, 'length', () => length);
  await visit('#/workflows/beta', true);
  assert.equal(state.prompts, 1);
  assert.equal(location.hash, '#/workflows/alpha');
  assert.equal(history.state.idx, index);
  assert.ok(description() === original);
  assert.equal(description().value, 'draft alpha');
  state.accept = true;
  await visit('#/workflows/beta', true);
  await until(() => description()?.value === 'saved beta');
  assert.equal(history.state.idx, index);
  count.mock.restore();
  await traverse(-1);
  assert.equal(location.hash, '#/docs/documents/first');
});

test('Knowledge links keep a single workspace and protect full-width edits on departure', async (t) => {
  const state = await mount(t, '#/docs/documents/first');
  await until(editor);
  await click('Preview');
  assert.equal(find('[data-view]').dataset.view, 'Preview');
  await click('Write');
  await editMarkdown();
  await act(async () => find('button[aria-label="Hide list"]').click());
  assert.equal(find('button[aria-label="Show list"]').getAttribute('aria-expanded'), 'false');
  await sidebar('Annotations');
  assert.equal(state.prompts, 1);
  assert.equal(editor().textContent, 'draft saved first');
  assert.equal(find('[data-view]').dataset.view, 'Write');
  assert.equal(
    find('button[aria-label="Show list"]').getAttribute('aria-controls'),
    find('aside.docs-library').id,
  );
  state.accept = true;
  await sidebar('Annotations');
  await until(() => find('input[aria-label="Search annotations"]'));
  assert.equal(location.hash, '#/docs/annotations');
  assert.equal(find('nav a[aria-current=page]').textContent, 'Annotations');
  assert.equal(find('.viewport').getAttribute('aria-label'), 'Annotations');
  assert.equal(find('[role=tablist]'), null);
  await sidebar('Templates');
  await until(() => button('note'));
  await click('note');
  assert.equal(location.hash, '#/docs/templates/note');
  await sidebar('Documents');
  await until(editor);
  assert.equal(location.hash, '#/docs/documents/first');
});

test('a template outage leaves a readable document with a local retry', async (t) => {
  const data = resources['/api/templates'];
  delete resources['/api/templates'];
  t.after(() => {
    resources['/api/templates'] = data;
  });
  await mount(t, '#/docs/documents/sdk/guide');
  await until(
    () => button('Retry templates') && document.body.textContent.includes('saved sdk/guide'),
  );
  assert.equal(button('Save document'), undefined);
  assert.equal(find('a[href="#/docs/documents/sdk/guide"]'), null);
  resources['/api/templates'] = data;
  await click('Retry templates');
  await until(() => editor() && button('Save document'));
  assert.equal(editor().textContent, 'saved sdk/guide');
  assert.equal(location.hash, '#/docs/documents/sdk/guide');
});

test('a new project can open its goal while the template request is still pending', async (t) => {
  const pending = Promise.withResolvers();
  const original = { ...resources };
  t.after(() => Object.assign(resources, original));
  transport.requests.length = 0;
  resources['/api/templates'] = pending.promise;
  resources['/api/docs'] = { documents: [], folders: [] };
  await mount(t, '#/docs/documents/goal');
  await until(
    () => find('aside.docs-library') && !document.body.textContent.includes('Loading documents'),
  );
  const template = { ...original['/api/templates'][0], id: 'goal', starter: '# Goal' };
  await act(async () => pending.resolve([template]));
  await until(() => editor()?.textContent === '# Goal');
  assert.ok(!transport.requests.includes('/api/docs/goal'));
  assert.equal(unload(), true);
});

test('retry fetches a missing template and keeps the document address across views', async (t) => {
  const existing = resources['/api/templates'];
  t.after(() => {
    resources['/api/templates'] = existing;
  });
  resources['/api/templates'] = [];
  await mount(t, '#/docs/documents/sdk/guide');
  await until(() => button('Retry templates'));
  resources['/api/templates'] = existing;
  await click('Retry templates');
  await until(editor);
  assert.equal(editor().textContent, 'saved sdk/guide');
  await sidebar('Templates');
  await until(() => button('note'));
  await sidebar('Documents');
  await until(editor);
  assert.equal(location.hash, '#/docs/documents/sdk/guide');
  assert.equal(editor().textContent, 'saved sdk/guide');
});

test('an existing goal cannot be created again from the new document list', async (t) => {
  const original = { ...resources };
  t.after(() => Object.assign(resources, original));
  const goal = { ...documents[0], id: 'goal', template: 'goal', body: '# Goal' };
  resources['/api/docs/goal'] = goal;
  resources['/api/docs'] = { documents: [...documents, goal], folders: [] };
  resources['/api/templates'] = [
    ...resources['/api/templates'],
    { ...resources['/api/templates'][0], id: 'goal' },
  ];
  await mount(t, '#/docs');
  await until(() => editor()?.textContent === '# Goal');
  await click('+ New document');
  assert.deepEqual(
    [...document.querySelectorAll('.docs-options b')].map((item) => item.textContent),
    ['note'],
  );
  assert.equal(unload(), false);
});

test('blank annotation creation removes the previous suggested range and query', async (t) => {
  const state = await mount(t, '#/docs/annotations/new?path=file.rs&start_line=3&end_line=5');
  await until(() => find('[name=path]')?.value === 'file.rs');
  state.accept = true;
  await click('+ New annotation');
  await until(() => find('[name=path]')?.value === '');
  assert.equal(location.hash, '#/docs/annotations/new');
});
