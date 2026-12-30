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
const { createMemoryRouter, RouterProvider } = await import('react-router');
const { EditorView } = await import('@codemirror/view');

async function until(find) {
  for (let i = 0; i < 100 && !find(); i++)
    await act(async () => {
      await new Promise((resolve) => setTimeout(resolve, 10));
    });
  assert.ok(find(), document.body.textContent.slice(-250));
}

async function mount(t, mode, initial = '/') {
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
  const router = createMemoryRouter([{ path: '*', element: createElement(Docs, { mode }) }], {
    initialEntries: [initial],
  });
  t.after(async () => {
    await act(() => root.unmount());
    router.dispose();
  });
  await act(async () => root.render(createElement(RouterProvider, { router })));
  return (path) => act(async () => router.navigate(path));
}

test('create from an empty catalog, preview and reuse ordered starter headings', async (t) => {
  let posted, outline;
  const create = Promise.withResolvers();
  const save = Promise.withResolvers();
  const files = Promise.withResolvers();
  t.mock.method(globalThis, 'fetch', async (request) => {
    const path = new URL(request.url).pathname;
    if (path === '/api/selections') {
      outline = await request.json();
      return files.promise;
    }
    if (path === '/api/docs/release-plan') return save.promise;
    if (path === '/api/docs') return Response.json({ documents: [], folders: [] });
    assert.equal(path, '/api/templates');
    if (request.method === 'GET') return Response.json([]);
    assert.equal(request.method, 'POST');
    posted = await request.json();
    await create.promise;
    return Response.json({ ...posted, min_files: 0, max_files: 10, folder_allowed: true });
  });
  const visit = await mount(t, 'workspace', '/docs/templates');
  await until(() => button('New template'));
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
  assert.equal(document.querySelector('dd').textContent, 'Markdown sections');
  assert.equal(document.querySelector('.docs-work details'), null);
  await visit('/docs/documents');
  await until(() => button('+ New document')?.disabled === false);
  await click('+ New document');
  assert.equal(document.querySelector('.docs-options b').textContent, 'release');
  await act(async () => document.querySelector('.docs-options button').click());
  await until(() => button('Edit links'));
  assert.match(document.body.textContent, /Depends onNone/);
  await click('Edit links');
  await until(() => document.querySelector('[role="dialog"]'));
  const links = document.querySelector('[role="dialog"]');
  assert.equal(links.querySelector('input[required]').value, '.');
  assert.match(links.textContent, /Repository root/);
  assert.doesNotMatch(document.body.textContent, /Files 0\/10/);
  await act(async () => links.querySelector('[aria-label="Browse file path"]').click());
  const picker = [...document.querySelectorAll('[role="dialog"]')].find((item) => item !== links);
  assert.equal(picker.querySelector('[role="status"]').textContent, 'Loading files…');
  await until(() => outline);
  assert.deepEqual(outline, { code_outline: { targets: ['.'], offset: 0 } });
  await act(async () => files.reject(new Error('offline')));
  assert.equal(picker.querySelector('[role="status"]'), null);
  assert.match(picker.querySelector('[role="alert"]').textContent, /offline/);
  await act(async () =>
    [...picker.querySelectorAll('button')].find((el) => el.textContent === 'Cancel').click(),
  );
  assert.equal(document.querySelector('[role="dialog"]'), links);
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

test('custom rules are optional, distinct, counted by code point and previewed in order', async (t) => {
  const posts = [];
  t.mock.method(globalThis, 'fetch', async (request) => {
    if (request.method === 'GET') return Response.json([]);
    const body = await request.json();
    posts.push(body);
    return Response.json({ ...body, shape: 'sections' });
  });
  await mount(t, 'templates');
  await until(() => button('New template'));
  await click('New template');
  const form = document.querySelector('form');
  form.elements.namedItem('id').value = 'handoff';
  form.elements.namedItem('purpose').value = 'Plan a handoff';
  const field = form.elements.namedItem('rules');
  const rules = Array.from({ length: 99 }, (_, i) => 'Rule ' + i);
  rules.push('📄'.repeat(1000));
  for (const [value, message] of [
    ['Name the owner.\n Name the owner. ', /duplicate/],
    [rules.join('\n') + '\nExtra', /100 writing rules/],
    ['📄'.repeat(1001), /1,000 characters/],
  ]) {
    field.value = value;
    await click('Create template');
    assert.match(form.querySelector('[role=alert]').textContent, message);
    assert.equal(posts.length, 0);
  }
  field.value = '  ' + rules.join(' \r\n') + '\n\t \n\u0085\n';
  await click('Create template');
  assert.deepEqual(posts, [
    {
      id: 'handoff',
      description: 'Plan a handoff',
      max_chars: 100000,
      starter: '',
      sections: [],
      rules,
    },
  ]);
  const guide = document.querySelector('.docs-work details');
  assert.ok(guide.open);
  assert.deepEqual(
    [...guide.querySelectorAll('li')].map((item) => item.textContent),
    rules,
  );
});

const entities = {
  id: 'types',
  description: 'Describe the source model',
  shape: 'entities',
  rules: ['Use code names.', 'Define leaves first.'],
  sections: ['Entities'],
  starter:
    '# Source model\n\n## Entities\n\n| Entity | Definition | Parts |\n| --- | --- | --- |\n| | | |',
  example: [
    '# Project files',
    '## Entities',
    '| Entity | Definition | Parts |',
    '| --- | --- | --- |',
    '| `File` | One source file. | — |',
    '| `Files` | The project’s source files. | `File` |',
  ].join('\n'),
  folder_allowed: true,
  min_files: 0,
  max_files: 10,
  max_chars: 10000,
};
const legacy = {
  id: 'source/files',
  title: 'Source files',
  template: entities.id,
  revision: '7',
  body: '# Source files\n\nSee [the source](src/line.rs#L1).',
  location: 'src',
  files: ['src/line.rs'],
  folders: ['src'],
  stale: true,
  changed: [],
  template_violation: 'Rewrite this essay as an Entities table.',
};

function serveDocument(t, doc) {
  const writes = [];
  t.mock.method(globalThis, 'fetch', async (request) => {
    const path = new URL(request.url).pathname;
    if (path === '/api/templates') return Response.json([entities]);
    if (path === '/api/docs') return Response.json({ documents: [doc], folders: ['src'] });
    assert.equal(path, '/api/docs/source%2Ffiles');
    if (request.method === 'GET') return Response.json(doc);
    const body = await request.json();
    writes.push(body);
    return Response.json({
      ...doc,
      ...body,
      revision: '8',
      stale: false,
      changed: [],
      template_violation: null,
    });
  });
  return writes;
}

test('template details show only the example supplied by the template', async (t) => {
  const withoutExample = { ...entities, id: 'plain', example: undefined };
  const exampleOnly = {
    ...entities,
    id: 'guide',
    shape: 'sections',
    rules: [],
    example: '# Guide',
  };
  t.mock.method(globalThis, 'fetch', async () =>
    Response.json([entities, withoutExample, exampleOnly]),
  );
  await mount(t, 'templates');
  await until(() => button('types'));
  const example = () => document.querySelector('.docs-work details pre');
  assert.equal(document.querySelector('.docs-work dd').textContent, 'Entities table');
  assert.equal(example().textContent, entities.example);
  await click('plain');
  assert.equal(example(), null);
  assert.doesNotMatch(document.querySelector('.docs-work summary').textContent, /Example/);
  await click('guide');
  assert.equal(document.querySelector('.docs-work dd').textContent, 'Markdown sections');
  assert.equal(example().textContent, exampleOnly.example);
});

test('a saved essay stays readable with its template violation and no fictitious changed paths', async (t) => {
  serveDocument(t, legacy);
  await mount(t, 'read');
  await until(() => document.querySelector('.docs-work a[href="src/line.rs#L1"]'));
  assert.ok(!document.querySelector('.docs-list').textContent.includes(legacy.template_violation));
  assert.ok(
    document.querySelector('.docs-warning').textContent.includes(legacy.template_violation),
  );
  assert.equal(document.querySelector('.docs-warning details'), null);
  assert.ok(document.querySelector('a[href="#/docs/documents/source/files"]'));
});

test('the editor guides an entities rewrite and preserves the Markdown and source links', async (t) => {
  const writes = serveDocument(t, { ...legacy, changed: legacy.files });
  await mount(t);
  await until(() => button('Save document') && document.querySelector('.docs-work .cm-content'));
  const work = document.querySelector('.docs-work');
  assert.equal(work.textContent.split(legacy.template_violation).length, 2);
  assert.deepEqual(
    [...work.querySelectorAll('.docs-warning code')].map((el) => el.textContent),
    legacy.files,
  );
  assert.doesNotMatch(work.textContent, /reflect the file changes/);
  assert.ok(button('Save document').disabled);
  const changes = work.querySelector('.docs-warning details');
  assert.equal(changes.open, false);
  assert.match(changes.querySelector('summary').textContent, /Review 1 changed path/);
  const guide = work.querySelector('details:has(pre)');
  assert.equal(guide.open, false);
  assert.equal(guide.querySelector('pre').textContent, entities.example);
  assert.deepEqual(
    [...guide.querySelectorAll('li')].map((el) => el.textContent),
    entities.rules,
  );
  const editor = EditorView.findFromDOM(work.querySelector('.cm-content'));
  const replace = (insert) =>
    act(async () => editor.dispatch({ changes: { from: 0, to: editor.state.doc.length, insert } }));
  assert.equal(editor.state.doc.toString(), legacy.body);
  await replace(entities.starter);
  assert.match(work.querySelector('.docs-footer').textContent, /Line 7.*name/);
  assert.ok(button('Save document').disabled);
  const body = entities.example.replace('One source file.', '[One file](src/line.rs#L1).');
  await replace(body);
  assert.ok(work.querySelector('table a[href="src/line.rs#L1"]'));
  assert.ok(!button('Save document').disabled);
  await click('Save document');
  const { id, template, files, folders, location, revision } = legacy;
  assert.deepEqual(writes, [{ id, template, files, folders, location, revision, body }]);
  assert.equal(work.querySelector('.docs-warning'), null);
  assert.ok(!document.body.textContent.includes(legacy.template_violation));
});
