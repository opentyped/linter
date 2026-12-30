import assert from 'node:assert/strict';
import { test } from 'node:test';
import { act, createElement, createRef } from 'react';
import {
  api,
  button,
  change,
  click,
  field,
  reviewRun,
  select,
  setup,
  studio,
  summary,
  until,
} from './studio.mjs';

const renderComponent = await setup();
globalThis.FormData = window.FormData;
const { EditorView } = await import('@codemirror/view');
const { createMemoryRouter, RouterProvider, useParams } = await import('react-router');
const vite = await studio();

const tools = [
  'workflow_submit',
  'workflow_start',
  'catalog_save',
  'arch_check',
  'catalog_search',
  'docs_search',
  'annotations_search',
].map((name) => ({
  name,
  description: name,
  inputSchema: {},
}));
const task = {
  id: 'ui/check',
  description: 'Check a dialog',
  when: 'Review',
  example:
    '- **Input** `src/help.ts` opens Help.\n- **Action** Press Escape.\n- **Result** Help closes.',
  instructions: 'Press Escape',
  done: '- **Deliverable** A keyboard test.\n- **Check** Focus returns.',
  skills: [],
  outputs: {
    report: { type: 'data', description: 'Focus after Escape', schema: { type: 'object' } },
  },
};
const group = { name: 'keyboard', objective: 'Check focus', tasks: [task.id] };
const catalog = {
  skills: [],
  tasks: [task],
  origins: { 'task/ui/check': 'project', 'workflow/alpha': 'project', 'workflow/beta': 'project' },
  workflows: ['alpha', 'beta'].map((id) => ({
    id,
    description: id,
    stages: [{ name: 'review', groups: [group], consolidation: 'combine' }],
  })),
};
const { run, group: assignment, brief } = reviewRun();
run.name = 'alpha';
const note = {
  id: 'note',
  description: 'A short note about one file.',
  starter: '',
  sections: [],
  shape: 'sections',
  rules: ['Explain the constraint.'],
  min_files: 1,
  max_files: 1,
  max_chars: 2000,
  folder_allowed: false,
};
const reads = {
  '/api/catalog': catalog,
  '/api/runs': [summary(run)],
  '/api/runs/7': run,
  '/api/assignments/dialog-7/brief': brief,
  '/api/templates': [note],
};

const { draftGuard, Navigation, useNavigationGuard } = await vite.ssrLoadModule('/src/route.ts');
const { Studio } = await vite.ssrLoadModule('/src/_components/studio/index.tsx');
const { Tools } = await vite.ssrLoadModule('/src/pages/tools/page.tsx');
const { TemplateDialog } = await vite.ssrLoadModule('/src/pages/docs/_components/new-template.tsx');
const { Docs } = await vite.ssrLoadModule('/src/pages/docs/page.tsx');

const switchView = createRef();
const changeView = (view) => act(async () => switchView.current(view));

function Page() {
  const { tool } = useParams();
  const guard = useNavigationGuard();
  let page;
  if (tool === 'studio')
    page = createElement(Studio, {
      guard: draftGuard,
      switchView,
      views: ['workflow', 'task', 'run'],
    });
  else if (tool === 'template') page = createElement(TemplateDialog, { onSaved() {} });
  else if (tool === 'templates' || tool === 'save') page = createElement(Docs, { mode: tool });
  else page = createElement(Tools, { active: tool, tools: { data: tools }, onProjectChange() {} });
  return createElement(Navigation, { value: guard }, page);
}

const find = (selector) => document.querySelector(selector);
const unload = () => !window.dispatchEvent(new window.Event('beforeunload', { cancelable: true }));
const ready = (selector) => until(() => find(selector));

async function markdown(value, label) {
  const selector = label ? '.cm-content[aria-label="' + label + '"]' : '.cm-content';
  await ready(selector);
  const view = EditorView.findFromDOM(find(selector));
  await act(async () => {
    view.dispatch({ changes: { from: 0, to: view.state.doc.length, insert: value } });
  });
}

async function mount(t, tool, resources = {}) {
  const state = { discard: false, prompts: 0 };
  globalThis.confirm = window.confirm = (message) => {
    if (message.startsWith('Save ')) return true;
    state.prompts++;
    return state.discard;
  };
  state.write = (path) => assert.fail(path);
  state.reads = { ...reads, ...resources };
  state.calls = api(t, (path, body, method) =>
    method === 'GET' ? state.reads[path] : state.write(path, body),
  );
  const router = createMemoryRouter([{ path: '/tools/:tool', Component: Page }], {
    initialEntries: ['/tools/' + tool],
  });
  const render = renderComponent(t, RouterProvider);
  t.after(() => {
    router.dispose();
    assert.equal(unload(), false);
  });
  await render({ router });
  await ready('button');
  state.leave = () => act(async () => router.navigate('/tools/arch_check'));
  return state;
}

for (const [tool, label, loading, match, href] of [
  [
    'docs_search',
    'Search documents',
    'Searching documents…',
    { id: 'sdk/guide', title: 'Guide', template: 'note', location: '.' },
    '#/docs/documents/sdk/guide',
  ],
  [
    'annotations_search',
    'Search annotations',
    'Searching annotations…',
    { id: 2, group: 'sdk', path: 'src/sdk.ts', scope: 'file' },
    '#/docs/annotations/2',
  ],
]) {
  test(`${tool} filters by status and run without creating a draft`, async (t) => {
    const state = await mount(t, tool);
    const input = find('.sheet input[type=search]');
    const result = () => find(`a[href="${href}"]`);
    const requests = [];
    const pending = Promise.withResolvers();
    state.write = async (path, body) => {
      requests.push([path, body]);
      await pending.promise;
      const matches = [{ ...match, stale: body.stale ?? false, excerpt: 'SDK setup' }];
      return Response.json({ result: JSON.stringify({ ranking: 'text', matches }) });
    };
    assert.ok(button(label).disabled);
    await change(input, '  SDK  ');
    await click(label);
    assert.equal(find('[role=status]').textContent, loading);
    await act(async () => pending.resolve());
    assert.match(result().textContent, /SDK setup/);
    await select('Review status', 'current');
    assert.equal(result(), null);
    await click(label);
    await select('Review status', 'stale');
    await select('Linked run', '7');
    await click(label);
    assert.match(result().textContent, /Needs review/);
    await select('Linked run', '');
    assert.equal(result(), null);
    await select('Review status', 'all');
    await click(label);
    const path = '/api/tools/' + tool;
    assert.deepEqual(requests, [
      [path, { query: 'SDK' }],
      [path, { query: 'SDK', stale: false }],
      [path, { query: 'SDK', stale: true, workflow_id: 7 }],
      [path, { query: 'SDK' }],
    ]);
    await state.leave();
    assert.equal(state.prompts, 0);
  });
}

test('catalog search validates the query and sends only the selected definition type', async (t) => {
  const state = await mount(t, 'catalog_search');
  const input = find('input[type=search]');
  const search = t.mock.fn(() => Response.json({ result: '{"ranking":"text","matches":[]}' }));
  state.write = search;
  await change(input, '!!!');
  assert.ok(button('Search catalog').disabled);
  await change(input, 'a'.repeat(1025));
  assert.ok(button('Search catalog').disabled);
  await change(input, '  review  ');
  await select('Definition type', 'task');
  await act(async () => {
    input.dispatchEvent(new window.KeyboardEvent('keydown', { key: 'Enter', bubbles: true }));
  });
  assert.deepEqual(search.mock.calls[0].arguments, [
    '/api/tools/catalog_search',
    { query: 'review', kind: 'task' },
  ]);
  assert.match(document.body.textContent, /No matches/);
});

test('workflow edits block switching until discarded or saved and a failed start keeps the request', async (t) => {
  const state = await mount(t, 'studio');
  await change(field('Workflow description'), 'unsaved');
  assert.equal(button('Start run'), undefined);
  await changeView('run');
  assert.equal(state.prompts, 1);
  assert.equal(field('Workflow description').value, 'unsaved');
  await click('Discard edits');
  assert.equal(unload(), false);
  assert.equal(field('Workflow description').value, 'alpha');
  await change(field('Workflow description'), 'edited');
  const saved = { ...catalog.workflows[0], description: 'edited' };
  state.reads['/api/catalog'] = { ...catalog, workflows: [saved, catalog.workflows[1]] };
  state.write = (_, body) => body;
  await click('Save workflow');
  await until(() => button('Start run'));
  assert.deepEqual(
    state.calls.filter(([method]) => method === 'PUT'),
    [['PUT', '/api/catalog/workflow/alpha', saved]],
  );
  assert.equal(field('Workflow description').value, 'edited');
  assert.equal(unload(), false);
  await click(find('button[aria-current=false]'));
  assert.equal(field('Workflow description').value, 'beta');
  await changeView('run');
  await until(() => button('Agent instructions'));
  await changeView('workflow');
  await until(() => button('Start run'));
  assert.equal(field('Workflow description').value, 'edited');
  await click('Start run');
  await until(() => button('Resume #7'));
  const start = () => click(button('Start run', find('[role=dialog]')));
  await change(field('Run request'), 'run alpha');
  await select('Mode', 'plan');
  state.write = () => {
    throw new Error('start failed');
  };
  await start();
  assert.match(find('[role=dialog]').textContent, /start failed/);
  assert.equal(unload(), true, 'A failed start must keep the request protected from unloading');
  await state.leave();
  assert.equal(state.prompts, 2);
  assert.equal(field('Run request').value, 'run alpha');
  const next = reviewRun(8);
  const started = { ...next.run, name: 'alpha', mode: 'plan', request: 'run alpha' };
  state.reads['/api/assignments/dialog-8/brief'] = { ...next.brief, request: started.request };
  state.reads['/api/runs/8'] = started;
  state.reads['/api/runs'] = [summary(started), summary(run)];
  state.write = () => started;
  await start();
  await until(() => find('h2')?.textContent === 'alpha · #8');
  assert.deepEqual(
    state.calls.filter(([method]) => method === 'POST'),
    Array(2).fill(['POST', '/api/runs', { name: 'alpha', request: 'run alpha', mode: 'plan' }]),
  );
  assert.equal(unload(), false);
  await changeView('workflow');
  await until(() => button('Start run'));
  await click('Start run');
  assert.equal(field('Run request').value, '');
});

test('a failed blocker submission keeps its assignment and guards a pending departure', async (t) => {
  const state = await mount(t, 'workflow_submit');
  await ready('input[aria-hidden=true]');
  await select('Run', '7');
  await until(() => document.body.textContent.includes('Assignment'));
  await select('Assignment', assignment.id);
  await ready('input[type=checkbox]');
  await click(find('input[type=checkbox]'));
  const reason = () => field('What is blocking this task?');
  await change(reason(), 'Missing fixture');
  await state.leave();
  assert.equal(state.prompts, 1);
  assert.equal(reason().value, 'Missing fixture');
  const pending = Promise.withResolvers();
  state.write = () => pending.promise;
  await click('Pause assignment');
  await state.leave();
  await act(async () => pending.reject(new Error('failed submission')));
  assert.equal(state.prompts, 1);
  assert.equal(reason().value, 'Missing fixture');
  assert.match(document.body.textContent, /failed submission/);
  assert.equal(unload(), true);
  const blocked = structuredClone(run);
  blocked.stages[0].assignments[0].status = 'blocked';
  state.reads['/api/runs/7'] = blocked;
  state.write = () => ({ result: JSON.stringify(blocked) });
  await click('Pause assignment');
  await until(() => document.body.textContent.includes('No eligible assignment'));
  assert.deepEqual(
    state.calls.filter(([method]) => method === 'POST'),
    Array(2).fill([
      'POST',
      '/api/tools/workflow_submit',
      { assignment: assignment.id, position: 2, blocked: 'Missing fixture' },
    ]),
  );
  assert.equal(unload(), false);
});

test('workflow_start retains requests across refresh and clears only the submitted workflow', async (t) => {
  const state = await mount(t, 'workflow_start');
  const old = reviewRun(9);
  old.group.status = 'blocked';
  const previous = { ...old.run, name: 'alpha', mode: 'plan' };
  state.reads['/api/runs'] = [summary(previous), summary(run)];
  state.reads['/api/runs/9'] = previous;
  const request = () => field('Request and constraints');
  await until(() => document.querySelectorAll('input[aria-hidden=true]').length === 2);
  await change(request(), 'request one');
  await select('Workflow', 'alpha');
  const loaded = () => document.body.textContent.includes('Previous run');
  await until(loaded);
  await select('Mode', 'plan');
  await state.leave();
  assert.equal(state.prompts, 1);
  await click('Refresh');
  await until(loaded);
  assert.equal(request().value, 'request one');
  await select('Previous run', '9');
  await until(() => find('a[href="#/workflows/runs/9"]'));
  assert.equal(field('New requirements').value, '');
  await change(field('New requirements'), 'replace requirements');
  assert.equal(button('Start revision').disabled, false);
  await select('Workflow', 'beta');
  state.reads['/api/runs/9'] = { ...previous, stages: reviewRun(9).run.stages };
  assert.equal(request().value, '');
  await change(request(), 'request two');
  const started = { ...run, id: 10, name: 'beta', request: 'request two' };
  state.write = () => ({ result: JSON.stringify(started) });
  await click('Start run');
  assert.equal(request().value, '');
  assert.equal(unload(), true);
  await click('alpha · Run #9');
  await until(() => document.body.textContent.includes('must finish'));
  assert.equal(field('New requirements').value, 'replace requirements');
  assert.equal(button('Start revision').disabled, true);
  state.reads['/api/runs/9'] = previous;
  await click('Refresh');
  await until(() => button('Start revision')?.disabled === false);
  state.write = () => ({
    result: JSON.stringify({
      ...previous,
      id: 11,
      previous_run: 9,
      request: 'replace requirements',
    }),
  });
  await click('Start revision');
  await until(loaded);
  assert.equal(request().value, 'request one');
  assert.equal(unload(), true);
  state.write = () => ({
    result: JSON.stringify({ ...run, id: 12, mode: 'plan', request: 'request one' }),
  });
  await click('Start run');
  assert.deepEqual(
    state.calls.filter(([method]) => method === 'POST').map(([, path, body]) => [path, body]),
    [
      ['/api/tools/workflow_start', { name: 'beta', mode: 'full', request: 'request two' }],
      [
        '/api/tools/workflow_start',
        { name: 'alpha', mode: 'plan', previous_run: 9, request: 'replace requirements' },
      ],
      ['/api/tools/workflow_start', { name: 'alpha', mode: 'plan', request: 'request one' }],
    ],
  );
  assert.equal(unload(), false);
});

test('an incomplete task guards navigation until reverted or explicitly discarded', async (t) => {
  const state = await mount(t, 'catalog_save');
  await select('Definition type', 'task');
  await change(field('Task description'), 'Review a dialog');
  await state.leave();
  assert.equal(field('Task description').value, 'Review a dialog');
  assert.equal(state.prompts, 1);
  await change(field('Task description'), '');
  assert.equal(unload(), false);
  await change(field('Task description'), 'Review a dialog');
  state.discard = true;
  await state.leave();
  assert.ok(button('Check project'));
  assert.equal(unload(), false);
});

test('saving a task leaves the skill draft protected until its own save succeeds', async (t) => {
  const state = await mount(t, 'catalog_save');
  await change(find('[data-kind] input[role=combobox]'), 'ui/write');
  await markdown('instructions');
  await select('Definition type', 'task');
  await change(field('Task description'), 'Review a dialog');
  await state.leave();
  assert.equal(state.prompts, 1);
  assert.equal(field('Task description').value, 'Review a dialog');
  await change(find('[data-kind] input[role=combobox]'), 'ui/other');
  await markdown('When reviewing a dialog', 'When');
  await markdown('Press Escape', 'Instructions');
  await markdown('- **Deliverable** A keyboard test.\n- **Check** Focus returns.', 'Done when');
  assert.equal(button('Save definition').disabled, true);
  await markdown(
    '- **Input** `src/help.ts` opens Help.\n- **Action** Press Escape.\n- **Result** Help closes.',
    'Worked example',
  );
  assert.ok(button('Save definition').disabled);
  await click('+ Add output');
  await change(field('Output name'), 'report');
  await change(field('Output description'), 'Focus after Escape');
  const save = t.mock.fn((_, { item }) => Response.json({ result: JSON.stringify(item) }));
  state.write = save;
  await click('Save definition');
  const [path, { item }] = save.mock.calls[0].arguments;
  assert.equal(path, '/api/tools/catalog_save');
  assert.equal(item.id, 'ui/other');
  assert.equal(item.instructions, 'Press Escape');
  assert.deepEqual(item.outputs, task.outputs);
  assert.equal(unload(), true);
  await ready('[data-kind=task]');
  await select('Definition type', 'skill');
  await ready('.cm-content');
  assert.equal(find('[data-kind] input[role=combobox]').value, 'ui/write');
  assert.equal(find('.cm-content').textContent, 'instructions');
  state.write = () => {
    throw new Error('save failed');
  };
  await click('Save definition');
  assert.equal(unload(), true);
  assert.match(document.body.textContent, /save failed/);
  const pending = Promise.withResolvers();
  state.write = () => pending.promise;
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
  const reverted = { limit: unload() };
  await change(find('textarea[name=rules]'), 'Name the owner.');
  assert.equal(unload(), true);
  await change(find('textarea[name=rules]'), '');
  reverted.rules = unload();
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
  assert.deepEqual(
    reverted,
    { limit: false, rules: false },
    'Reverting template fields should release the navigation guard',
  );
});

test('template creation blocks Escape, preserves failure and follows navigation after success', async (t) => {
  const state = await mount(t, 'template');
  await click('New template');
  await change(find('input[name=id]'), 'release');
  await change(find('input[name=purpose]'), 'Release plan');
  const pending = Promise.withResolvers();
  state.write = () => pending.promise;
  await click('Create template');
  await escape();
  await state.leave();
  assert.equal(find('dialog').open, true);
  assert.equal(state.prompts, 0);
  await act(async () => pending.reject(new Error('create failed')));
  assert.equal(find('input[name=purpose]').value, 'Release plan');
  assert.equal(unload(), true);
  const retry = Promise.withResolvers();
  state.write = () => retry.promise;
  await click('Create template');
  await state.leave();
  await act(async () => retry.resolve(Response.json({ id: 'release' })));
  assert.ok(button('Check project'));
  assert.equal(unload(), false);
});

test('a document draft survives a stale save and uses the reviewed revision only after confirmation', async (t) => {
  const path = '/api/docs/sdk%2Fguide';
  const base = {
    id: 'sdk/guide',
    title: 'Guide',
    template: 'note',
    location: 'sdk',
    files: ['sdk/client.ts'],
    folders: [],
    workflow_id: 7,
    stale: false,
    changed: [],
    revision: 'one',
    body: 'Original guidance',
  };
  const state = await mount(t, 'save', {
    '/api/docs': { documents: [base], folders: ['sdk'] },
    [path]: base,
  });
  const body = 'My updated guidance';
  await markdown(body, 'Document body');
  assert.equal(unload(), true);
  const incoming = { ...base, body: 'Revised by another author', revision: 'two' };
  state.reads[path] = incoming;
  const pending = Promise.withResolvers();
  state.write = () => pending.promise;
  await click('Save document');
  await state.leave();
  assert.equal(button('Save document').disabled, true);
  await act(async () =>
    pending.resolve(
      Response.json(
        {
          kind: 'aborted',
          reason: 'stale_revision',
          message: 'Document changed',
          details: { metadata: { id: base.id } },
        },
        { status: 409 },
      ),
    ),
  );
  await until(() => button('Keep editing my draft'));
  assert.equal(state.prompts, 0);
  assert.equal(find('.docs-conflict pre').textContent, incoming.body);
  assert.equal(find('.docs-markdown .cm-content').textContent, body);
  assert.equal(button('Save document').disabled, true);
  await click('Keep editing my draft');
  const writes = () => state.calls.filter(([method]) => method !== 'GET');
  assert.equal(writes().length, 1);
  assert.equal(unload(), true);
  state.write = () => ({ ...base, body, revision: 'three' });
  await click('Save document');
  assert.equal(unload(), false);
  assert.equal(button('Save document').disabled, true);
  const { id, template, location, files, folders, workflow_id } = base;
  assert.deepEqual(
    writes(),
    ['one', 'two'].map((revision) => [
      'PUT',
      path,
      { id, template, location, files, folders, workflow_id, body, revision },
    ]),
  );
});

test('editing a built-in template creates a full override and reset uses the new revision', async (t) => {
  const path = '/api/templates/note';
  const builtin = { origin: 'builtin', builtin: note, current: note, revision: 'one' };
  const state = await mount(t, 'templates', { [path]: builtin });
  await until(() => button('Edit template'));
  assert.equal(button('Reset to built-in'), undefined);
  await click('Edit template');
  const template = {
    ...note,
    description: 'A note for reviewers.',
    starter: '# Review',
    rules: ['Explain the risk.'],
  };
  await change(find('textarea[name=purpose]'), template.description);
  await change(find('textarea[name=rules]'), template.rules[0]);
  await markdown(template.starter, 'Starter text');
  assert.equal(unload(), true);
  const override = { ...builtin, origin: 'override', current: template, revision: 'two' };
  state.reads[path] = override;
  state.write = () => override;
  await click('Save template');
  await until(() => button('Reset to built-in'));
  assert.equal(unload(), false);
  assert.match(find('.docs-work').textContent, /Compare with built-in/);
  const writes = () => state.calls.filter(([method]) => method !== 'GET');
  assert.deepEqual(writes(), [['PUT', path, { revision: 'one', template }]]);
  await click('Edit template');
  const next = { ...template, description: 'My local edit' };
  await change(find('textarea[name=purpose]'), next.description);
  const latest = {
    ...override,
    current: { ...template, description: 'Edited by a teammate' },
    revision: 'three',
  };
  state.reads[path] = latest;
  state.write = () =>
    Response.json(
      {
        kind: 'aborted',
        reason: 'stale_revision',
        message: 'Template changed',
      },
      { status: 409 },
    );
  await click('Save template');
  assert.match(find('dialog[open] [role=alert]').textContent, /latest version/);
  assert.equal(find('textarea[name=purpose]').value, next.description);
  assert.equal(unload(), true);
  assert.deepEqual(writes().slice(1), [['PUT', path, { revision: 'two', template: next }]]);
  await click('Cancel');
  assert.ok(find('dialog[open]'));
  state.discard = true;
  await click('Cancel');
  await until(() => find('.docs-work').textContent.includes(latest.current.description));
  assert.equal(unload(), false);
  state.discard = false;
  await click('Reset to built-in');
  assert.equal(writes().length, 2);
  state.discard = true;
  state.reads[path] = builtin;
  state.write = () => ({ id: note.id });
  await click('Reset to built-in');
  await until(() => button('Edit template') && !button('Reset to built-in'));
  assert.equal(state.prompts, 4);
  assert.deepEqual(writes().slice(2), [['DELETE', path, { revision: 'three' }]]);
  assert.ok(find('.docs-work').textContent.includes(note.description));
  assert.doesNotMatch(find('.docs-work').textContent, /Compare with built-in/);
});
