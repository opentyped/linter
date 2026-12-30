import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { Window } from 'happy-dom';
import { act, createElement } from 'react';
import { createServer } from 'vite';

const window = new Window({ url: 'http://localhost/#/issues' });
Object.assign(globalThis, { window, document: window.document, IS_REACT_ACT_ENVIRONMENT: true });
const dom = ['Node', 'HTMLElement', 'DocumentFragment', 'Element', 'getComputedStyle'];
const view = ['MutationObserver', 'OffscreenCanvas', 'ResizeObserver'];
const frames = ['requestAnimationFrame', 'cancelAnimationFrame'];
for (const key of [...dom, ...view, ...frames]) globalThis[key] = window[key];
globalThis.Request = class extends Request {
  constructor(input, options) {
    super(typeof input === 'string' ? new URL(input, location.href) : input, options);
  }
};
globalThis.location = window.location;
const transport = { fetch: () => assert.fail('Unexpected source request') };
globalThis.fetch = (request) => transport.fetch(request);
after(() => window.happyDOM.close());

const { createRoot } = await import('react-dom/client');
const vite = await createServer({
  configFile: false,
  server: { middlewareMode: true, hmr: false, watch: null },
  resolve: { alias: { '@': process.cwd() + '/src' } },
});
after(() => vite.close());
const { HashRouter } = await import('react-router');
const { Layout } = await vite.ssrLoadModule('/src/layout.tsx');
const { Findings } = await vite.ssrLoadModule('/src/pages/issues/page.tsx');
const finding = {
  rule: 'single',
  path: 'src/main.rs',
  message: 'Helper called only once',
  hint: 'Move the operation to its owner',
  spec: 8,
  line: 14,
  revision: 'checked',
  firm: false,
};

const target = 'src/main.rs:14';
const find = (selector) => document.querySelector(selector);
const all = (selector) => [...document.querySelectorAll(selector)];
const click = (element) => act(async () => element.click());

function selection(item) {
  const selected = { target, line: 14, revision: finding.revision, role: 'selected', ...item };
  return Response.json({ files: [{ items: [selected] }] });
}

function sourceFile(t, source, options) {
  t.mock.method(transport, 'fetch', async () => selection({ source, ...options }));
}

async function openCode(link = preview()) {
  await click(link);
  await waitFor(() => find('aside samp'));
}

async function mount(t, content) {
  const root = createRoot(document.body);
  t.after(async () => {
    await act(async () => root.unmount());
    window.history.replaceState(null, '', '#/issues');
  });
  await act(async () => root.render(content));
}

function show(t, problems = { data: [finding] }, retry) {
  const shell = { page: 'issues', path: '/issues', title: 'Issues', tools: {}, switchView: {} };
  const page = createElement(Findings, { arch: {}, problems, retry, skipped: [] });
  return mount(t, createElement(HashRouter, { window }, createElement(Layout, shell, page)));
}

function search(text) {
  const input = find('input[type=search]');
  return act(async () => {
    const value = Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value');
    value.set.call(input, text);
    input.dispatchEvent(new window.Event('input', { bubbles: true }));
  });
}

test('filtering issues searches all rows and resets pagination', async (t) => {
  const data = Array.from({ length: 102 }, (_, index) => ({ ...finding, line: index + 1 }));
  data[101].hint = 'First-party exception';
  await show(t, { data });
  assert.match(find('input[type=search]').getAttribute('aria-description'), /hint/);
  assert.equal(issues().length, 100);
  await click(all('button').find((b) => b.textContent === 'Show more'));
  assert.equal(issues().length, 102);
  const last = issues()[101].hash;
  await search('  FIRST-Party ');
  assert.equal(issues().length, 1);
  assert.match(preview().textContent, /src\/main.rs:102/);
  assert.equal(preview().hash, last);
  await search('');
  assert.equal(issues().length, 100);
});

test('Issues groups changed files by document without hiding template violations', async (t) => {
  const message = 'Document needs review.';
  const issue = { ...finding, rule: 'docs', line: null, firm: true, message };
  const review = { ...issue, document: 'graph/concepts' };
  const located = { ...review, line: 1, document: 'other' };
  const template = {
    ...review,
    path: '.stopslop/documents/graph/concepts.md',
    message: 'Fails its template.',
  };
  await show(t, { data: [issue, located, review, { ...review, path: 'other.rs' }, template] });
  assert.equal(issues().length, 4);
  assert.match(preview().textContent, /Cannot suppress/);
  assert.match(issues()[1].textContent, /Document needs review/);
  assert.match(issues()[3].textContent, /Fails its template/);
  await search('GRAPH/concepts');
  assert.equal(issues().length, 2);
  assert.equal(find('[aria-label="2 issues"]').textContent, '2 of 4');
  assert.match(preview().textContent, /2 dependencies changed/);
  await click(preview());
  const files = all('aside a[href^="#/layers/"]').map((link) => link.textContent);
  assert.deepEqual(files, [issue.path, 'other.rs']);
  const link = find('aside a[href^="#/docs"]');
  assert.equal(link.hash, '#/docs/documents/graph/concepts');
  assert.equal(find('.results a[href^="#/docs"]').hash, link.hash);
  assert.equal(link.getAttribute('aria-label'), 'Open document graph/concepts');
  await search('other.rs');
  assert.equal(issues().length, 1);
  await click(preview());
  assert.equal(find('aside li mark').textContent, 'other.rs');
});

test('a check error never masquerades as an empty report', async (t) => {
  await show(t, { error: 'Could not read the project' });
  assert.match(find('[role="alert"]').textContent, /Could not read/);
  assert.equal(find('h3'), null);
});

test('a firm finding keeps its warning when opening code from the keyboard', async (t) => {
  sourceFile(t, 'return <h2>Title</h2>;', { target: 'src/header.tsx:1', line: 1 });
  await show(t, { data: [{ ...finding, path: 'src/header.tsx', firm: true, line: 1 }] });
  const button = preview();
  assert.match(button.textContent, /Cannot suppress/);
  button.focus();
  await openCode(button);
  assert.match(find('aside').textContent, /Cannot suppress/);
  assert.equal(find('samp .hljs-name').textContent, 'h2');
  const description = find('pre').getAttribute('aria-description');
  assert.equal(description, 'Highlighted line 1: return <h2>Title</h2>;');
  const escape = new window.KeyboardEvent('keydown', { key: 'Escape', bubbles: true });
  await act(async () => find('aside').dispatchEvent(escape));
  assert.equal(find('aside'), null);
  assert.ok(document.activeElement === button, 'focus returns to the issue');
});

async function waitFor(find) {
  for (let attempt = 0; attempt < 100 && !find(); attempt++) {
    await act(async () => new Promise((resolve) => setTimeout(resolve, 10)));
  }
  assert.ok(find(), document.body.textContent.slice(-350));
  return find();
}

const issues = () => all('ul a[href^="#/issues/"]');
const preview = () => issues()[0];
const close = () => click(find('[aria-label="Close issue"]'));

test('a click reads only the chosen line window, highlights it and keeps the list in place', async (t) => {
  const requests = [];
  const source = 'fn check() {\n    emit("<script>");\n}';
  t.mock.method(transport, 'fetch', async (request) => {
    requests.push([new URL(request.url).pathname, await request.json()]);
    return selection({ target, line: 13, source });
  });
  await show(t, { data: [finding, { ...finding, path: '.', line: null }] });
  assert.deepEqual(requests, []);
  const targetLink = preview().hash;
  assert.equal(issues().length, 2);
  assert.ok(find('.results a[href="#/rules/definitions/single"]'));
  await openCode();
  const code_expand = { targets: [target], context: 8 };
  assert.deepEqual(requests, [['/api/selections', { code_expand }]]);
  assert.equal(location.hash, targetLink);
  assert.equal(preview().getAttribute('aria-current'), 'true');
  assert.equal(find('samp').textContent, source);
  assert.ok(find('aside a[href="#/rules/definitions/single"]'));
  assert.ok(find('aside a[href="#/rules/source/8"]'));
  assert.ok(find('aside').textContent.includes(finding.hint));
  const link = find('a[href^="#/docs/annotations/new"]');
  assert.deepEqual(Object.fromEntries(new URLSearchParams(link.hash.split('?')[1])), {
    path: finding.path,
    start_line: '14',
    end_line: '14',
    source_revision: finding.revision,
  });
  assert.equal(find('aside script'), null);
  const code = find('pre');
  assert.equal(code.getAttribute('role'), 'group');
  assert.equal(code.getAttribute('aria-label'), target);
  assert.equal(code.getAttribute('aria-description'), 'Highlighted line 14:     emit("<script>");');
  assert.equal(code.textContent, '13\n14\n15' + source);
  assert.equal(find('mark').getAttribute('data-line'), '14');
  assert.equal(find('mark').getAttribute('aria-hidden'), 'true');
  assert.equal(find('pre b').textContent, '13\n14\n15');
  await close();
  assert.equal(find('aside'), null);
  assert.equal(window.location.hash, '#/issues');
  assert.equal(issues().length, 2);
});

test('a changed file cannot highlight an old line, rechecking dismisses the preview', async (t) => {
  const retry = t.mock.fn();
  sourceFile(t, 'moved()', { revision: 'updated' });
  await show(t, { data: [finding] }, retry);
  const button = preview();
  button.focus();
  await click(button);
  await waitFor(() => find('aside [role=alert], aside samp'));
  assert.match(find('aside').textContent, /file changed/i);
  assert.equal(find('aside :is(samp, mark, a[href^="#/docs/annotations"])'), null);
  const recheck = find('[role=alert] button');
  assert.equal(recheck.textContent, 'Recheck');
  await click(recheck);
  assert.equal(retry.mock.calls.length, 1);
  assert.equal(find('aside'), null);
  await act(async () => new Promise(requestAnimationFrame));
  assert.ok(document.activeElement === button, 'a surviving trigger keeps focus');
});

test('a preview must actually include the requested line, even when the revision matches', async (t) => {
  const { sourceContext } = await vite.ssrLoadModule('/src/api/findings.ts');
  let item;
  t.mock.method(transport, 'fetch', async () => Response.json({ files: [{ items: [item] }] }));
  const read = () => sourceContext(finding, new AbortController().signal);
  const valid = { target, line: 14, revision: finding.revision, source: 'return;\n' };
  const lines = [15, 13, 13.5, 0].map((line) => ({ line }));
  for (const invalid of [...lines, { source: '' }, { target: 'src/main.rs:12' }]) {
    item = { ...valid, ...invalid };
    await assert.rejects(read, /No source available/, JSON.stringify(invalid));
  }
  item = { ...valid, line: 13, source: 'return;\r\n\r\n' };
  assert.deepEqual(await read(), item);
});

test('source keeps its scroller and selection when the viewport changes', async (t) => {
  const { innerWidth: width, innerHeight: height } = window;
  window.happyDOM.setViewport({ width: 375, height: 667 });
  t.after(() => window.happyDOM.setViewport({ width, height }));
  const source = 'value '.repeat(600);
  sourceFile(t, source);
  await show(t);
  await openCode();
  assert.equal(find('aside'), document.activeElement);
  const scroller = find('aside pre');
  assert.equal(scroller.tabIndex, 0);
  const sample = scroller.querySelector('samp');
  assert.equal(sample.textContent, source);
  assert.equal(sample.parentNode, scroller.querySelector('mark').parentNode);
  assert.notEqual(sample.parentNode, scroller);
  await act(async () => window.happyDOM.setViewport({ width: 1280, height: 800 }));
  assert.equal(find('aside pre'), scroller);
  assert.equal(transport.fetch.mock.calls.length, 1);
});

test('a location without a verified file keeps its navigation link and no code action', async (t) => {
  await show(t, { data: [{ ...finding, revision: undefined }] });
  await click(preview());
  assert.equal(find('aside a[href^="#/layers/"]').textContent, 'src/main.rs:14');
  assert.equal(find('aside pre, aside [role=status], aside [role=alert]'), null);
});

test('a Layers issue opens source without changing the selected file', async (t) => {
  const { Problems } = await vite.ssrLoadModule('/src/pages/layers/_components/panel/problem.tsx');
  const onSelect = t.mock.fn();
  const recheck = t.mock.fn();
  const source = 'first()\nfocus()\nlast()';
  t.mock.getter(window.HTMLElement.prototype, 'clientHeight', () => 300);
  sourceFile(t, source, { line: 13 });
  const problems = [finding, { ...finding, path: 'other.rs' }];
  const files = [{ path: finding.path }];
  await mount(t, createElement(Problems, { problems, files, skipped: [], onSelect, recheck }));
  assert.equal(all('.problem').length, 1);
  await click(find('.problem [aria-haspopup="dialog"]'));
  await waitFor(() => find('[role=dialog] samp'));
  assert.equal(find('mark').getAttribute('data-line'), '14');
  assert.equal(find('samp').textContent, source);
  assert.equal(find('pre').getAttribute('aria-description'), 'Highlighted line 14: focus()');
  await click(find('[aria-label="Close preview"]'));
  assert.equal(onSelect.mock.calls.length, 0);
  assert.equal(recheck.mock.calls.length, 0);
  await click(find('.problem button'));
  assert.deepEqual(onSelect.mock.calls[0].arguments, [finding.path]);
  assert.equal(transport.fetch.mock.calls.length, 1);
});

test('a Go preview highlights keywords, an unknown extension stays readable', async (t) => {
  const content = 'func price() int { return 2 }';
  t.mock.method(transport, 'fetch', async (request) => {
    const { code_expand } = await request.json();
    return selection({ target: code_expand.targets[0], source: content });
  });
  await show(t, { data: ['invoice.go', 'unknown.ext'].map((path) => ({ ...finding, path })) });
  const [go, other] = issues();
  await openCode(go);
  assert.equal(find('samp .hljs-keyword')?.textContent, 'func');
  await close();
  await openCode(other);
  assert.equal(find('samp').textContent, content);
  assert.equal(find('samp span'), null);
});

test('spec issues use the checked spec without opening ignored files to code search', async (t) => {
  const requests = [];
  const lines = Array.from({ length: 17 }, (_, i) => `rule ${i + 1}`);
  t.mock.method(transport, 'fetch', async (request) => {
    requests.push(new URL(request.url).pathname);
    return Response.json({ spec: lines.join('\r\n'), specRevision: finding.revision });
  });
  await show(t, { data: [{ ...finding, rule: 'spec', path: '.stopslop/stopslop.spec' }] });
  await openCode();
  assert.deepEqual(requests, ['/api/architecture']);
  assert.equal(find('samp').textContent, lines.slice(5).join('\n'));
  assert.equal(find('mark').getAttribute('data-line'), '14');
  assert.ok(find('aside a[href="#/rules/source/14"]'));
  assert.ok(find('aside a[href="#/rules/source/8"]'));
});

test('closing an unfinished preview aborts it, and an absent source stays local to its panel', async (t) => {
  let signal;
  t.mock.method(transport, 'fetch', async (request) => {
    if (!signal) {
      signal = request.signal;
      return new Promise((resolve, reject) => {
        signal.addEventListener('abort', () => reject(signal.reason));
      });
    }
    return Response.json({ kind: 'not_found', message: 'Source moved' }, { status: 404 });
  });
  await show(t);
  await click(preview());
  await waitFor(() => signal);
  assert.match(find('aside [role=status]').textContent, /Loading source/);
  await close();
  assert.equal(signal.aborted, true);
  await click(preview());
  await waitFor(() => find('aside [role=alert]'));
  assert.match(find('aside [role=alert]').textContent, /Source moved/);
  assert.equal(find('.results [role=alert]'), null);
});

test('a blank target line is described without inserting text into the source', async (t) => {
  sourceFile(t, 'first()\r\n\r\n', { line: 13 });
  await show(t);
  await openCode();
  assert.equal(find('pre').getAttribute('aria-description'), 'Highlighted line 14 is blank');
  assert.equal(find('samp').textContent, 'first()\r\n');
});

test('Recheck focuses search while Issues and Layers replace their findings', async (t) => {
  const { Root } = await vite.ssrLoadModule('/src/root.tsx');
  t.mock.getter(window.HTMLElement.prototype, 'clientHeight', () => 300);
  t.mock.method(window.OffscreenCanvas.prototype, 'getContext', () => ({
    fillRect() {},
    getImageData: () => ({ data: [0, 0, 0, 255] }),
  }));
  const report = { findings: [{ ...finding, revision: 'ab'.repeat(32) }], unasked: [] };
  const file = { path: finding.path, lines: 20, places: [], cluster: null };
  const data = {
    '/api/architecture': { spec: 'project', locked: true },
    '/problems.json': report,
    '/map.json': { name: 'project', files: [file], ties: [], layers: [] },
    '/api/selections': { files: [{ items: [{ target, revision: 'changed' }] }] },
  };
  t.mock.method(transport, 'fetch', async (request) =>
    Response.json(await data[new URL(request.url).pathname]),
  );

  async function checkFocus(trigger) {
    const button = await waitFor(trigger);
    const search = find('input[type=search]');
    await act(async () => button.focus());
    await click(button);
    const recheck = await waitFor(() => find(':is(aside,[role=dialog]) [role=alert] button'));
    const next = Promise.withResolvers();
    data['/problems.json'] = next.promise;
    await act(async () => recheck.focus());
    await click(recheck);
    assert.equal(button.isConnected, false);
    await waitFor(() => document.activeElement === search);
    await act(async () => next.resolve(report));
    await waitFor(trigger);
    assert.ok(document.activeElement === search);
  }

  await mount(t, createElement(Root));
  await checkFocus(preview);
  await click(find('nav a[title=Layers]'));
  await click(await waitFor(() => find('header button.issues')));
  await checkFocus(() => find('.problem [aria-haspopup=dialog]'));
});
