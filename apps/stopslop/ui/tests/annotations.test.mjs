import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { Window } from 'happy-dom';
import { act, createElement, StrictMode } from 'react';
import { finishGroup, finishStage, reviewRun, studio, summary } from './studio.mjs';

const window = new Window({ url: 'http://localhost/#/annotations' });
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
const vite = await studio();
after(() => window.happyDOM.close());

const sha = 'ab'.repeat(32);
const first = {
  id: 7,
  scope: 'lines',
  path: 'src/bank.ts',
  start_line: 4,
  end_line: 6,
  group: 'Billing',
  workflow_id: 3,
  stale: false,
  revision: 'one',
  note: 'Check the total.',
};
const stale = {
  ...first,
  id: 9,
  start_line: 14,
  end_line: 14,
  group: 'Parsing',
  stale: true,
  workflow_id: null,
  revision: 'two',
  note: 'Previous advice',
};
const historyRun = reviewRun(3);
finishGroup(historyRun);
finishStage(historyRun);
const { run } = historyRun;
const tools = ['annotations_read', 'annotations_save', 'annotations_delete', 'code_expand'].map(
  (name) => ({ name, description: name, inputSchema: {} }),
);

function selection({ targets: [target], context }, revision = sha) {
  const path = target.slice(0, target.lastIndexOf(':'));
  const focus = Number(target.slice(path.length + 1));
  if (path === 'gone.rs' || focus > 200) {
    return Response.json({ kind: 'not_found', message: 'Source unavailable' }, { status: 404 });
  }
  const line = Math.max(1, focus - context);
  const source = Array.from(
    { length: Math.min(200, focus + context) - line + 1 },
    (_, i) => 'line ' + (i + line),
  ).join('\n');
  return Response.json({ files: [{ path, items: [{ target, source, line, revision }] }] });
}

let state;
globalThis.fetch = async (req) => {
  const { pathname: path, search } = new URL(req.url);
  const id = Number(path.split('/').at(-1));
  if (path === '/api/architecture') return Response.json({ spec: '', locked: false });
  if (path === '/api/tools') return Response.json(tools);
  if (path === '/api/catalog')
    return Response.json({ skills: [], tasks: [], workflows: [], origins: {} });
  if (path === '/api/runs') return Response.json([summary(run)]);
  if (path === '/api/runs/3') return Response.json(run);
  if (path === '/api/selections') {
    const { code_expand } = await req.json();
    state.reads.push(code_expand);
    return state.preview(code_expand, req.signal);
  }
  if (req.method === 'POST' && path === '/api/annotation-targets') {
    const target = await req.json();
    state.targets.push(target);
    return Response.json({ path: target.path, scope: target.scope, source_revision: sha });
  }
  if (req.method === 'POST' && path === '/api/tools/annotations_search') {
    const input = await req.json();
    state.searches.push(input);
    const rows = input.availability === 'unavailable' ? state.unavailable : state.rows;
    const matches = rows.map(({ note, ...row }) => ({ ...row, excerpt: note }));
    return Response.json({ result: JSON.stringify({ ranking: 'text', matches }) });
  }
  if (req.method === 'GET') {
    if (path === '/api/annotations') {
      state.queries.push(search);
      if (search === '?availability=unavailable')
        return Response.json({ annotations: state.unavailable });
      return state.list?.promise ?? Response.json({ annotations: state.rows });
    }
    const item = [...state.rows, ...state.unavailable].find((row) => row.id === id);
    return item
      ? Response.json(item)
      : Response.json({ kind: 'not_found', message: 'Missing annotation' }, { status: 404 });
  }
  const body = await req.json();
  state.writes.push([req.method, path, body]);
  if (state.write) return state.write.promise;
  state.rows = state.rows.filter((row) => row.id !== id);
  if (req.method === 'DELETE') return Response.json({ id });
  const saved = { scope: 'lines', ...body, id: id || 11, revision: 'saved', stale: false };
  delete saved.source_revision;
  state.rows.push(saved);
  return Response.json(saved);
};
const { Root } = await vite.ssrLoadModule('/src/root.tsx');
const { annotateLink } = await vite.ssrLoadModule('/src/api/routes.ts');

const find = (selector) => document.querySelector(selector);
const button = (name) =>
  [...document.querySelectorAll('button')].find((el) => el.textContent === name);
const click = (name) => act(async () => button(name).click());
const field = (name) => find('[name="' + name + '"]');
const unload = () => !window.dispatchEvent(new window.Event('beforeunload', { cancelable: true }));
const visit = (hash) =>
  act(async () => {
    history.pushState(null, '', hash);
    window.dispatchEvent(new window.PopStateEvent('popstate', { state: null }));
  });

function change(input, value) {
  return act(async () => {
    Object.getOwnPropertyDescriptor(Object.getPrototypeOf(input), 'value').set.call(input, value);
    input.dispatchEvent(new window.Event('input', { bubbles: true }));
  });
}

async function until(check) {
  for (let i = 0; i < 100 && !check(); i++)
    await act(async () => new Promise((resolve) => setTimeout(resolve, 10)));
  assert.ok(check(), location.hash + ' ' + document.body.textContent.slice(-450));
}

async function mount(t, hash = '#/annotations', rows = [first, stale]) {
  state = {
    rows,
    unavailable: [],
    queries: [],
    searches: [],
    targets: [],
    reads: [],
    writes: [],
    preview: (q) => selection(q),
    prompts: [],
  };
  window.confirm = (text) => {
    state.prompts.push(text);
    return !!state.accept;
  };
  await visit(hash);
  const root = createRoot(document.body);
  t.after(async () => {
    await act(async () => root.unmount());
    assert.equal(unload(), false);
  });
  await act(async () => root.render(createElement(StrictMode, null, createElement(Root))));
}

test('groups, stale filter and explicit review of the exact current lines', async (t) => {
  await mount(t);
  await until(() => find('mark'));
  assert.equal(find('nav a[aria-current=page]').textContent, 'Annotations');
  assert.equal(find('nav a[aria-current=page]').getAttribute('href'), '#/docs/annotations');
  assert.equal(find('mark').dataset.line, '4');
  assert.equal(find('mark').dataset.endLine, '6');
  assert.equal(document.querySelectorAll('aside details').length, 2);
  assert.doesNotMatch(find('aside').textContent, /Previous advice/);
  await act(async () => find('aside button[aria-pressed=false]').click());
  assert.equal(document.querySelectorAll('aside details').length, 1);
  await act(async () => find('aside details button').click());
  await until(() => button('Review'));
  assert.equal(location.hash, '#/docs/annotations/9');
  assert.match(find('[role=alert]').textContent, /Needs review/);
  await click('Review');
  await until(() => !button('Confirm review')?.disabled && find('mark'));
  assert.equal(field('note').value, stale.note);
  assert.equal(button('Save annotation'), undefined);
  assert.equal(state.writes.length, 0);
  await click('Confirm review');
  await until(() => button('Needs review 0'));
  assert.equal(button('Needs review 0').getAttribute('aria-pressed'), 'true');
  assert.match(find('.docs-work [role=status]').textContent, /No annotations need review/);
  assert.equal(location.hash, '#/docs/annotations');
  assert.equal(button('Delete'), undefined);
  assert.equal(find('mark'), null);
  const { stale: ignored, scope, ...expected } = stale;
  assert.deepEqual(state.writes, [
    ['PUT', '/api/annotations/9', { ...expected, source_revision: sha }],
  ]);
  assert.equal(find('[role=alert]'), null);
});

const refresh = () => act(async () => find('button[aria-label="Refresh annotations"]').click());
const search = () => find('input[aria-label="Search annotations"]');
const failList = () =>
  act(async () =>
    state.list.resolve(
      Response.json({ kind: 'unavailable', message: 'List unavailable' }, { status: 503 }),
    ),
  );

test('a linked note keeps its id while its source is missing and after it returns', async (t) => {
  const note = { ...first, id: 1, path: 'fees.ts', start_line: 2, end_line: 2 };
  const link = '#/docs/annotations/runs/3/1';
  await mount(t, link, [first, note]);
  await until(() => find('mark')?.dataset.line === '2');
  assert.deepEqual(state.queries, ['']);

  state.rows = [first];
  state.unavailable = [{ ...note, stale: true, revision: 'gone' }];
  await refresh();
  await until(() => button('Move note'));
  assert.equal(location.hash, link);
  assert.equal(button('Unavailable').getAttribute('aria-pressed'), 'true');
  assert.ok(button('Active 1') && button('Needs review 0'));
  assert.equal(find('.docs-work main p').textContent, note.note);
  assert.equal(find('mark'), null);
  assert.equal(state.reads.length, 1);
  await change(search(), 'total');
  await click('By intent');
  await until(() => find('aside details button[aria-current=true]'));
  assert.doesNotMatch(find('aside details').textContent, /Needs review/);

  state.rows = [first, note];
  state.unavailable = [];
  await refresh();
  await until(() => find('mark')?.dataset.line === '2');
  assert.equal(location.hash, link);
  assert.equal(button('Active 2').getAttribute('aria-pressed'), 'true');
  assert.ok(button('Edit'));
  assert.deepEqual(state.queries, ['', '', '?availability=unavailable', '']);
  assert.deepEqual(state.searches, [
    { query: 'total', availability: 'unavailable', workflow_id: 3 },
    { query: 'total', workflow_id: 3 },
  ]);
  assert.deepEqual(state.writes, []);
});

test('Unavailable supersedes a cached review and a pending move keeps the chosen filter', async (t) => {
  const file = {
    id: 1,
    scope: 'file',
    path: 'old.ts',
    group: 'Billing',
    note: first.note,
    workflow_id: 3,
  };
  const cached = { ...file, stale: true, revision: 'old', source_revision: 'cd'.repeat(32) };
  await mount(t, '#/docs/annotations/1', [cached, stale]);
  await until(() => button('Review'));
  assert.ok(button('Needs review 2'));

  // The file left the tree after the active list was read.
  state.rows = [stale];
  state.unavailable = [{ ...file, stale: true, revision: 'gone' }];
  await click('Unavailable');
  await until(() => button('Move note'));
  assert.deepEqual(state.queries, ['', '?availability=unavailable']);
  assert.ok(button('Needs review 1'));
  await click('Active 1');
  await until(() => find('mark')?.dataset.line === '14');
  assert.equal(document.querySelectorAll('aside details button').length, 1);
  await click('Unavailable');
  await until(() => button('Move note'));

  await click('Move note');
  assert.ok(button('Save annotation').disabled);
  await change(field('path'), first.path);
  await until(() => !button('Save annotation').disabled);
  assert.deepEqual(state.targets, [{ path: first.path, scope: 'file' }]);
  state.write = Promise.withResolvers();
  await click('Save annotation');
  await click('Needs review 1');
  const moved = { ...file, path: first.path, source_revision: sha };
  assert.deepEqual(state.writes, [['PUT', '/api/annotations/1', { ...moved, revision: 'gone' }]]);

  const saved = { ...moved, stale: false, revision: 'saved' };
  state.rows = [saved, stale];
  state.unavailable = [];
  await act(async () => state.write.resolve(Response.json(saved)));
  await until(() => find('mark')?.dataset.line === '14');
  assert.equal(location.hash, '#/docs/annotations/9');
  assert.equal(button('Needs review 1').getAttribute('aria-pressed'), 'true');
  await click('Active 2');
  await act(async () => find('aside button[title="File · src/bank.ts"]').click());
  await until(() => button('Edit'));
  assert.equal(location.hash, '#/docs/annotations/1');
  assert.equal(find('.docs-work main code').textContent, 'File · ' + first.path);
});

test('review advances in visible order, wraps on deletion and keeps search and run scope', async (t) => {
  const middle = { ...stale, workflow_id: 3 };
  const last = { ...middle, id: 12, group: 'Taxes', start_line: 21, end_line: 21 };
  const firstMatch = { ...middle, id: 10, group: 'Billing', start_line: 2, end_line: 2 };
  const excluded = { ...middle, id: 13, note: 'Different advice' };
  const path = '#/docs/annotations/runs/3';
  await mount(t, path, [last, { ...stale, id: 14 }, firstMatch, middle, excluded]);
  await until(() => find('mark'));
  await change(search(), 'Previous');
  await click('Needs review 4');
  await until(() => find('mark')?.dataset.line === '2');
  assert.equal(find('aside details button').getAttribute('aria-current'), 'true');
  await act(async () => document.querySelectorAll('aside details button')[1].click());
  await click('Review');
  await until(() => find('mark') && !button('Confirm review').disabled);
  await click('Confirm review');
  await until(() => find('mark')?.dataset.line === '21');
  assert.equal(location.hash, path + '/12');
  assert.equal(search().value, 'Previous');
  assert.equal(button('Needs review 3').getAttribute('aria-pressed'), 'true');
  state.accept = true;
  await click('Delete');
  await until(() => find('mark')?.dataset.line === '2');
  assert.equal(location.hash, path + '/10');
  await click('Delete');
  await until(() => button('Needs review 1'));
  assert.equal(location.hash, path);
  assert.equal(search().value, 'Previous');
  assert.match(find('.docs-work [role=status]').textContent, /No matching annotations need review/);
  assert.equal(button('Review') ?? button('Delete'), undefined);
  assert.deepEqual(
    state.writes.map(([, url]) => url),
    ['/api/annotations/9', '/api/annotations/12', '/api/annotations/10'],
  );
  state.rows.push(last);
  await refresh();
  await until(() => find('mark')?.dataset.line === '21');
  assert.equal(location.hash, path + '/12');
  assert.equal(search().value, 'Previous');
  assert.equal(button('Needs review 2').getAttribute('aria-pressed'), 'true');
});

test('refresh skips resolved or removed reviews without replacing an open draft', async (t) => {
  await mount(t, '#/docs/annotations/7', [{ ...first, stale: true }, stale]);
  await until(() => button('Needs review 2'));
  await click('Needs review 2');
  state.rows = [first, stale];
  await refresh();
  await until(() => find('mark')?.dataset.line === '14');
  assert.equal(location.hash, '#/docs/annotations/9');
  await click('Review');
  await change(field('note'), 'Keep my review');
  state.rows = [first];
  await refresh();
  await until(() => find('.docs-work').textContent.includes('Annotation not found in this view.'));
  assert.equal(field('note').value, 'Keep my review');
  assert.equal(button('Confirm review').disabled, true);
  assert.equal(location.hash, '#/docs/annotations/9');
  state.accept = true;
  await click('Cancel');
  await until(() => location.hash === '#/docs/annotations');
  assert.match(find('.docs-work [role=status]').textContent, /No annotations need review/);
});

test('one list request has one visible status and retry, even with the list hidden', async (t) => {
  await mount(t, '#/docs/annotations/7');
  await until(() => find('mark'));
  state.list = Promise.withResolvers();
  await refresh();
  await until(() => find('[role=status]'));
  assert.equal(document.querySelectorAll('[role=status]').length, 1);
  assert.match(find('.docs-work [role=status]').textContent, /Loading annotations/);
  await act(async () => find('button[aria-label="Hide list"]').click());
  await failList();
  await until(() => button('Retry'));
  assert.equal(document.querySelectorAll('[role=alert]').length, 1);
  assert.match(find('.docs-work [role=alert]').textContent, /List unavailable/);
  assert.equal(button('Retry').closest('aside, [inert]'), null);
  state.list = null;
  await click('Retry');
  await until(() => find('mark'));
  assert.equal(find('[role=alert]'), null);
  assert.equal(location.hash, '#/docs/annotations/7');
});

test('a failed list refresh keeps the draft and one retry, then saves with search intact', async (t) => {
  await mount(t, '#/docs/annotations/7');
  await until(() => button('Edit'));
  await change(search(), 'Billing');
  await click('Edit');
  await change(field('note'), 'Recheck totals');
  await until(() => !button('Save annotation').disabled);
  state.list = Promise.withResolvers();
  await refresh();
  await until(() => find('mark'));
  assert.equal(document.querySelectorAll('[role=status]').length, 1);
  assert.equal(button('Save annotation').disabled, true);
  await failList();
  await until(() => button('Retry'));
  assert.equal(document.querySelectorAll('[role=alert]').length, 1);
  assert.equal(field('note').value, 'Recheck totals');
  assert.equal(button('Save annotation').disabled, true);
  state.list = null;
  await click('Retry');
  await until(() => !button('Save annotation').disabled);
  await click('Save annotation');
  await until(() => button('Edit'));
  assert.equal(search().value, 'Billing');
  assert.equal(button('Active 2').getAttribute('aria-pressed'), 'true');
  assert.equal(find('.docs-work main p').textContent, 'Recheck totals');
  assert.equal(location.hash, '#/docs/annotations/7');
});

test('new link preserves the path and inclusive range, validates inputs and uses the current file revision', async (t) => {
  const path = 'src/a + #b%.ts';
  await mount(t, annotateLink(path, 5, 8, sha));
  await until(() => find('mark'));
  assert.equal(field('path').value, path);
  assert.equal(field('end_line').value, '8');
  await change(field('group'), ' Review ');
  await change(field('note'), '  Important  ');
  await change(field('end_line'), '3');
  assert.equal(find('mark'), null);
  assert.ok(button('Save annotation').disabled);
  await change(field('end_line'), '201');
  await until(() => find('[role=alert]'));
  assert.equal(find('samp'), null);
  assert.ok(button('Save annotation').disabled);
  await change(field('end_line'), '7');
  await until(() => find('mark'));
  await act(async () => find('[aria-label="Select line 2"]').click());
  await until(() => find('mark')?.dataset.line === '2');
  await act(async () =>
    find('[aria-label="Select line 9"]').dispatchEvent(
      new window.MouseEvent('click', { bubbles: true, shiftKey: true }),
    ),
  );
  await until(() => find('mark')?.dataset.endLine === '9');
  await click('Save annotation');
  await until(() => button('Edit'));
  assert.equal(location.hash, '#/docs/annotations/11');
  assert.deepEqual(state.writes, [
    [
      'POST',
      '/api/annotations',
      {
        path,
        group: 'Review',
        note: 'Important',
        start_line: 2,
        end_line: 9,
        workflow_id: null,
        source_revision: sha,
      },
    ],
  ]);
});

test('revision conflict holds navigation, preserves the draft and needs an explicit choice', async (t) => {
  await mount(t, '#/annotations/7');
  await until(() => button('Edit'));
  await click('Edit');
  await until(() => find('samp'));
  await change(field('note'), 'My draft');
  await act(async () => document.querySelectorAll('aside details button')[1].click());
  assert.ok(unload());
  assert.equal(field('note').value, 'My draft');
  state.write = Promise.withResolvers();
  await click('Save annotation');
  await act(async () => find('nav a[title="Issues"]').click());
  state.rows = [{ ...first, note: 'Newer saved note', revision: 'updated' }];
  await act(async () =>
    state.write.resolve(
      Response.json(
        { kind: 'aborted', reason: 'stale_revision', message: 'revision changed' },
        { status: 409 },
      ),
    ),
  );
  await until(() => button('Keep editing my draft'));
  assert.equal(location.hash, '#/annotations/7');
  assert.equal(state.prompts.length, 1);
  assert.equal(field('note').value, 'My draft');
  assert.ok(button('Save annotation').disabled);
  assert.match(find('section').textContent, /Newer saved note/);
  state.write = null;
  await click('Keep editing my draft');
  await until(() => !button('Save annotation').disabled);
  await click('Save annotation');
  await until(() => button('Edit'));
  assert.equal(unload(), false);
  assert.deepEqual(
    state.writes.map(([, , body]) => [body.revision, body.note]),
    [
      ['one', 'My draft'],
      ['updated', 'My draft'],
    ],
  );
});

test('a single-line draft validates its target and saves trimmed Unicode text at the limits', async (t) => {
  await mount(t, annotateLink(first.path, 4, 4, sha));
  await until(() => find('mark'));
  const group = '😀'.repeat(80);
  const note = 'a'.repeat(4000);
  const disabled = () => button('Save annotation').disabled;
  await change(field('note'), ' ' + note + ' ');
  for (const bad of ['', ' ', group + 'x', 'two\u2028lines', 'two\tcolumns']) {
    await change(field('group'), bad);
    assert.ok(disabled());
  }
  await change(field('group'), ' ' + group + ' ');
  assert.equal(disabled(), false);
  for (const bad of [' ', note + 'x']) {
    await change(field('note'), bad);
    assert.ok(disabled());
  }
  await change(field('note'), ' ' + note + ' ');
  await change(field('end_line'), '');
  for (const bad of ['0', '-1', '2.1', '', String(2 ** 32)]) {
    await change(field('start_line'), bad);
    assert.ok(disabled());
  }
  await change(field('start_line'), '4');
  await change(field('path'), '.stopslop/local/stopslop.db');
  assert.ok(disabled());
  assert.match(document.body.textContent, /Database files cannot be tracked/);
  await change(field('path'), first.path);
  await until(() => !disabled());
  assert.equal(state.writes.length, 0);
  await click('Save annotation');
  await until(() => button('Edit'));
  assert.deepEqual(state.writes, [
    [
      'POST',
      '/api/annotations',
      {
        path: first.path,
        start_line: 4,
        end_line: 4,
        group,
        note,
        workflow_id: null,
        source_revision: sha,
      },
    ],
  ]);
});

test('tool modes share the workspace, protect an annotation draft and confirm deletion by revision', async (t) => {
  await mount(t, '#/tools/annotations_read');
  await until(() => find('mark'));
  assert.ok(find('a[href="#/docs/annotations/7"]'));
  assert.equal(button('+ New annotation') ?? button('Edit') ?? button('Delete'), undefined);
  const tool = (name) =>
    act(async () => find('a[href="#/tools/annotations_' + name + '"]').click());
  await tool('save');
  await until(() => field('note'));
  assert.equal(button('Delete'), undefined);
  await change(field('note'), 'protected');
  assert.equal(find('nav a[aria-current=page]').getAttribute('href'), '#/tools/annotations_save');
  await tool('delete');
  assert.equal(field('note').value, 'protected');
  assert.equal(state.prompts.length, 1);
  state.accept = true;
  await tool('delete');
  await until(() => button('Delete'));
  assert.equal(button('Edit') ?? button('+ New annotation'), undefined);
  state.accept = false;
  await click('Delete');
  assert.match(state.prompts.at(-1), /Delete annotation #7/);
  assert.equal(state.writes.length, 0);
  state.accept = true;
  await click('Delete');
  await until(() => find('a[href="#/docs/annotations/9"]'));
  assert.deepEqual(state.writes, [['DELETE', '/api/annotations/7', { revision: first.revision }]]);
});

test('a run links to its own annotations and preselects the workflow on create', async (t) => {
  await mount(t, '#/workflows/run:3');
  await until(() => find('a[href="#/docs/annotations/runs/3"]'));
  assert.ok(document.body.textContent.includes(run.request));
  await visit('#/annotations/run:3');
  await until(() => find('mark'));
  assert.ok(find('a[href="#/workflows/runs/3"]'));
  assert.equal(document.querySelectorAll('aside details button').length, 1);
  await click('+ New annotation');
  await until(() => find('select')?.value === '3');
  await change(field('group'), 'Sample');
  await change(field('note'), 'Note');
  await change(field('path'), first.path);
  await until(() => !button('Save annotation').disabled);
  await click('Save annotation');
  await until(() => button('Edit'));
  assert.equal(location.hash, '#/docs/annotations/runs/3/11');
  assert.equal(state.writes[0][2].workflow_id, 3);
  assert.equal(state.writes[0][2].end_line, 1);
});

test('code_expand uses the method bounds even if the body target and the displayed chunk differ', async (t) => {
  await mount(t, '#/tools/code_expand');
  await until(() => field('targets'));
  const item = {
    target: 'src/bank.ts:19',
    line: 12,
    end_line: 120,
    source: '// docs\nmethod() {',
    role: 'selected',
    revision: sha,
  };
  state.preview = () =>
    Response.json({
      next: 1,
      files: [{ path: first.path, items: [item, { target: 'other.ts:9', role: 'consumer' }] }],
    });
  field('targets').value = item.target;
  await act(async () => field('targets').form.requestSubmit());
  const selector = 'a[href^="#/docs/annotations/new"]';
  await until(() => find(selector));
  assert.equal(document.querySelectorAll(selector).length, 1);
  const link = find(selector).getAttribute('href');
  state.preview = () =>
    Response.json({
      files: [{ path: first.path, items: [{ ...item, line: 98, source: 'return;' }] }],
    });
  await click('Next page');
  await until(() => find('samp')?.textContent === 'return;');
  assert.equal(find(selector).getAttribute('href'), link);
  state.preview = (q) => selection(q);
  await visit(link);
  await until(() => find('mark'));
  assert.equal(field('path').value, first.path);
  assert.equal(field('start_line').value, '12');
  assert.equal(field('end_line').value, '120');
  assert.deepEqual(
    state.reads.slice(-2),
    [12, 120].map((n) => ({ targets: [first.path + ':' + n], context: 30 })),
  );
  assert.match(find('section').textContent, /line 120/);
  await click('Show lines 43–89');
  await until(
    () => document.querySelectorAll('samp').length === 1 && find('mark')?.dataset.endLine === '120',
  );
  const code = [...document.querySelectorAll('samp')].map((node) => node.textContent).join('\n');
  assert.equal(code, Array.from({ length: 150 }, (_, i) => 'line ' + (i + 1)).join('\n'));
});

test('missing files and slow, superseded previews never authorize a write', async (t) => {
  await mount(t, annotateLink('gone.rs', 10, 10, sha));
  await until(() => find('[role=alert]'));
  assert.match(find('section').textContent, /Source unavailable/);
  await change(field('group'), 'Group');
  await change(field('note'), 'Preserved');
  assert.ok(button('Save annotation').disabled);
  let pending;
  const late = Promise.withResolvers();
  state.preview = (_, signal) => {
    pending = signal;
    return late.promise;
  };
  await change(field('path'), 'slow.rs');
  await until(() => pending);
  const current = 'cd'.repeat(32);
  state.preview = (q) => selection(q, current);
  await change(field('path'), 'current.rs');
  await until(() => button('Confirm review'));
  assert.ok(pending.aborted);
  await act(async () => late.resolve(selection(state.reads[1])));
  assert.equal(find('pre').getAttribute('aria-label'), 'current.rs:10');
  assert.equal(field('note').value, 'Preserved');
  await click('Confirm review');
  await until(() => button('Edit'));
  assert.equal(state.writes[0][2].source_revision, current);
});

test('range previews reject mixed revisions and cover overlapping windows once', async (t) => {
  await mount(t, annotateLink(first.path, 10, 50, sha));
  await until(() => find('mark'));
  assert.equal(find('samp').textContent.split('\n').length, 80);
  assert.equal(find('mark').dataset.endLine, '50');
  state.preview = (q) => selection(q, q.targets[0].endsWith(':10') ? sha : 'ff'.repeat(32));
  await act(async () => find('button[aria-label="Refresh annotations"]').click());
  await until(() => find('[role=alert]'));
  assert.match(find('[role=alert]').textContent, /file changed/);
  assert.equal(find('samp'), null);
  assert.ok(button('Save annotation').disabled);
});

test('a changed middle window invalidates both endpoints until a fresh preview succeeds', async (t) => {
  await mount(t, annotateLink(first.path, 20, 140, sha));
  await until(() => button('Show lines 51–109'));
  await change(field('group'), 'Methods');
  await change(field('note'), 'Whole method');
  assert.equal(button('Save annotation').disabled, false);
  state.preview = (q) => selection(q, 'be'.repeat(32));
  await click('Show lines 51–109');
  await until(() => find('section [role=alert]'));
  assert.equal(find('samp'), null);
  assert.ok(button('Save annotation').disabled);
  assert.equal(state.writes.length, 0);
  await click('Retry');
  await until(() => button('Confirm review'));
  assert.equal(field('note').value, 'Whole method');
});

test('a rejected file revision needs a new review, never an automatic resubmit', async (t) => {
  await mount(t, '#/annotations/7');
  await until(() => button('Edit'));
  await click('Edit');
  await change(field('note'), 'Current note');
  await until(() => !button('Save annotation').disabled);
  state.write = Promise.withResolvers();
  await click('Save annotation');
  const revision = 'dd'.repeat(32);
  state.preview = (q) => selection(q, revision);
  await act(async () =>
    state.write.resolve(
      Response.json(
        { kind: 'aborted', reason: 'stale_source', message: 'File changed' },
        { status: 409 },
      ),
    ),
  );
  await until(() => button('Confirm review'));
  assert.match(find('section').textContent, /File changed/);
  assert.equal(field('note').value, 'Current note');
  assert.equal(state.writes.length, 1);
  state.write = null;
  await click('Confirm review');
  await until(() => button('Edit'));
  assert.equal(state.writes[1][2].source_revision, revision);
});

test('a pending create finishes before navigation and leaves a link to the saved note', async (t) => {
  await mount(t, annotateLink(first.path, 4, 4, sha));
  await until(() => find('mark'));
  await change(field('group'), 'Subject');
  await change(field('note'), 'My note');
  await act(async () => find('button[aria-label="Hide list"]').click());
  state.write = Promise.withResolvers();
  await click('Save annotation');
  const progress = [...document.querySelectorAll('[role=status]')].find((el) =>
    el.textContent.includes('Saving annotation'),
  );
  assert.ok(progress);
  assert.equal(progress.closest('aside, [inert]'), null);
  await act(async () => find('nav a[title="Issues"]').click());
  assert.ok(unload());
  assert.ok(location.hash.startsWith('#/docs/annotations/new'));
  const saved = { ...first, id: 13, note: 'My note' };
  state.rows.push(saved);
  await act(async () => state.write.resolve(Response.json(saved)));
  await until(() => find('h2')?.textContent === 'Issues');
  assert.equal(location.hash, '#/issues');
  assert.equal(state.prompts.length, 0);
  await act(async () => history.back());
  await until(() => find('section')?.textContent.includes('My note'));
  assert.equal(location.hash, '#/docs/annotations/13');
  assert.equal(unload(), false);
});

test('a refreshed tool list keeps one selected sidebar link per tool', async (t) => {
  const { MemoryRouter } = await import('react-router');
  const { ToolNavigation } = await vite.ssrLoadModule('/src/pages/tools/page.tsx');
  const root = createRoot(document.body);
  t.after(() => act(async () => root.unmount()));
  const render = () =>
    act(async () =>
      root.render(
        createElement(
          MemoryRouter,
          { initialEntries: ['/tools/code_expand'] },
          createElement(ToolNavigation, {
            active: 'code_expand',
            tools: { data: structuredClone(tools) },
          }),
        ),
      ),
    );
  await render();
  await render();
  assert.equal(document.querySelectorAll('a[href="/tools/code_expand"]').length, 1);
  assert.equal(find('a[aria-current=page]').textContent, 'Read source');
});

test('failed deletion shows the updated note and requires a second confirmation', async (t) => {
  await mount(t, '#/annotations/7');
  await until(() => button('Delete'));
  state.accept = true;
  state.write = Promise.withResolvers();
  await click('Delete');
  state.rows = [{ ...first, revision: 'new', note: 'Someone else edited this note.' }];
  await act(async () =>
    state.write.resolve(
      Response.json(
        { kind: 'aborted', reason: 'stale_revision', message: 'Revision changed' },
        { status: 409 },
      ),
    ),
  );
  await until(() => find('section')?.textContent.includes(state.rows[0].note));
  assert.equal(state.writes.length, 1);
  assert.match(find('section [role=alert]').textContent, /Revision changed/);
  state.write = null;
  await click('Delete');
  await until(() => find('aside')?.textContent.includes('No annotations yet.'));
  assert.equal(state.prompts.length, 2);
  assert.deepEqual(state.writes[1], ['DELETE', '/api/annotations/7', { revision: 'new' }]);
  assert.equal(location.hash, '#/docs/annotations');
});

test('a run cannot edit or delete an annotation belonging to another view', async (t) => {
  await mount(t, '#/docs/annotations/runs/3/9');
  await until(() => document.body.textContent.includes('Annotation not found in this view.'));
  assert.equal(document.querySelectorAll('aside details button').length, 1);
  assert.equal(button('Review'), undefined);
  assert.equal(button('Delete'), undefined);
});

test('filtering away the selection hides destructive actions but preserves a draft', async (t) => {
  await mount(t, '#/docs/annotations/7');
  await until(() => button('Delete'));
  const search = find('input[aria-label="Search annotations"]');
  await change(search, 'no-match');
  assert.equal(button('Delete'), undefined);
  assert.equal(button('Edit'), undefined);
  await change(search, '');
  await click('Edit');
  await change(field('note'), 'Unfinished');
  await change(search, 'no-match');
  assert.equal(field('note').value, 'Unfinished');
  assert.equal(unload(), true);
});
