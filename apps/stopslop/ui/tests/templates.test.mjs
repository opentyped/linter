import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { Window } from 'happy-dom';
import { act, createElement } from 'react';
import { runnerImport } from 'vite';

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
const button = (label) =>
  [...document.querySelectorAll('button')].find((el) => el.textContent === label);
const click = (label) => act(async () => button(label).click());
Object.assign(globalThis, { FormData: window.FormData, location: window.location });
const { MemoryRouter } = await import('react-router');
const { EditorView } = await import('@codemirror/view');

async function until(find) {
  for (let i = 0; i < 100 && !find(); i++)
    await act(async () => {
      await new Promise((resolve) => setTimeout(resolve, 10));
    });
  assert.ok(find(), document.body.textContent.slice(-250));
}

test('create from an empty catalog, preview and reuse ordered starter headings', async (t) => {
  let posted;
  const create = Promise.withResolvers();
  const save = Promise.withResolvers();
  const files = Promise.withResolvers();
  t.mock.method(globalThis, 'fetch', async (request) => {
    const path = new URL(request.url).pathname;
    if (path === '/api/selections') return files.promise;
    if (path === '/api/docs/release-plan') return save.promise;
    if (path === '/api/docs') return Response.json({ documents: [], folders: [] });
    assert.equal(path, '/api/templates');
    if (request.method === 'GET') return Response.json([]);
    assert.equal(request.method, 'POST');
    posted = await request.json();
    await create.promise;
    return Response.json({ ...posted, min_files: 0, max_files: 10, folder_allowed: true });
  });
  const {
    module: { Docs },
  } = await runnerImport('./src/pages/docs/page.tsx', {
    plugins: [
      {
        name: 'eager-markdown',
        transform(_, id) {
          if (id.endsWith('/_components/markdown/index.tsx'))
            return 'export { default as Markdown } from "./editor"; export { default as MarkdownPreview } from "./preview";';
        },
      },
    ],
    resolve: { alias: { '@': process.cwd() + '/src' } },
  });
  const root = createRoot(document.body);
  t.after(async () => {
    await act(() => root.unmount());
  });
  await act(async () => root.render(createElement(MemoryRouter, null, createElement(Docs))));
  await until(() => button('Templates'));
  await click('Templates');
  await click('New template');
  await until(() => document.querySelector('dialog .cm-content'));
  const form = document.querySelector('form');
  form.elements.namedItem('id').value = 'release';
  form.elements.namedItem('purpose').value = 'Release plan';
  const starter = '# Release\n\n## Steps\n\n~~~\n## Example\n~~~\n\n## Checks\nRun tests.\n';
  const editor = EditorView.findFromDOM(form.querySelector('.cm-content'));
  await act(async () => {
    editor.dispatch({ changes: { from: 0, insert: starter } });
  });
  assert.equal(form.querySelector('[role="region"] h1').textContent, 'Release');
  const boxes = [...form.querySelectorAll('[name="section"]')];
  assert.deepEqual(
    boxes.map((input) => input.value),
    ['Steps', 'Checks'],
  );
  for (const input of boxes.reverse()) input.click();
  await click('Create template');
  const creating = form.querySelector('footer [role="status"]');
  assert.equal(creating?.textContent, 'Creating template…');
  assert.ok(!creating.closest('[aria-busy="true"], [inert]'));
  assert.ok(form.querySelector('button[type=submit]').disabled);
  await act(async () => create.resolve());
  assert.deepEqual(posted, {
    id: 'release',
    description: 'Release plan',
    starter,
    sections: ['Steps', 'Checks'],
    max_chars: 100000,
  });
  assert.equal(button('release').getAttribute('aria-pressed'), 'true');
  assert.match(document.body.textContent, /Optional files and directories/);
  await click('Documents');
  await until(() => button('+ New document')?.disabled === false);
  await click('+ New document');
  assert.equal(document.querySelector('.docs-options b').textContent, 'release');
  await act(async () => document.querySelector('.docs-options button').click());
  await until(() => button('Edit links'));
  assert.match(document.body.textContent, /Depends onNone/);
  await click('Edit links');
  await until(() => document.querySelector('[role="dialog"]'));
  assert.equal(document.querySelector('[role="dialog"] input[required]').value, 'Repository root');
  assert.doesNotMatch(document.body.textContent, /Files 0\/10/);
  await click('Browse');
  assert.equal(
    document.querySelector('.docs-browser [role="status"]').textContent,
    'Loading files…',
  );
  await act(async () => files.reject(new Error('offline')));
  assert.equal(document.querySelector('.docs-browser [role="status"]'), null);
  assert.match(document.querySelector('.docs-browser [role="alert"]').textContent, /offline/);
  await click('Cancel');
  assert.equal(document.querySelector('[role="dialog"]'), null);
  const input = document.querySelector('.docs-meta input');
  await act(async () => {
    Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value').set.call(
      input,
      'release-plan',
    );
    input.dispatchEvent(new window.Event('input', { bubbles: true }));
  });
  await click('Save document');
  const saving = document.querySelector('.docs-work [role="status"]');
  assert.equal(saving?.textContent, 'Saving document…');
  assert.ok(!saving.closest('[aria-busy="true"], [inert]'));
  await act(async () => save.reject(new Error('write failed')));
  assert.match(document.querySelector('.docs-work [role="alert"]').textContent, /write failed/);
  assert.equal(document.querySelector('.docs-meta input').value, 'release-plan');
  assert.ok(!button('Save document').disabled);
  assert.doesNotMatch(document.body.textContent, /Saving document/);
});
