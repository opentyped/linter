import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { Window } from 'happy-dom';
import { act, createElement } from 'react';
import { createServer } from 'vite';

const window = new Window({ url: 'http://localhost/#/issues' });
Object.assign(globalThis, { window, document: window.document, IS_REACT_ACT_ENVIRONMENT: true });
for (const key of [
  'Node',
  'HTMLElement',
  'DocumentFragment',
  'Element',
  'getComputedStyle',
  'MutationObserver',
  'OffscreenCanvas',
  'ResizeObserver',
  'requestAnimationFrame',
  'cancelAnimationFrame',
]) {
  globalThis[key] = window[key];
}
globalThis.Request = class extends Request {
  constructor(input, options) {
    super(typeof input === 'string' ? new URL(input, location.href) : input, options);
  }
};
globalThis.location = window.location;
const transport = {
  fetch: () => {
    throw new Error('Unexpected source request');
  },
};
globalThis.fetch = (request) => transport.fetch(request);
after(() => window.happyDOM.close());

const { createRoot } = await import('react-dom/client');
// Keep the module runner alive until the lazy source view opens.
const vite = await createServer({
  configFile: false,
  server: { middlewareMode: true, hmr: false, watch: null },
  resolve: { alias: { '@': process.cwd() + '/src' } },
});
after(() => vite.close());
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

async function show(t, problems, retry) {
  const root = createRoot(document.body);
  t.after(() => act(async () => root.unmount()));
  await act(async () => {
    root.render(createElement(Findings, { arch: {}, problems, retry, skipped: [] }));
  });
}

function search(text) {
  const input = document.querySelector('input[type=search]');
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

  const rows = () => document.querySelectorAll('article');
  assert.match(document.querySelector('label').textContent, /hint/);
  assert.equal(rows().length, 100);
  const next = [...document.querySelectorAll('button')].find((b) => b.textContent === 'Show more');
  await act(async () => next.click());
  assert.equal(rows().length, 102);
  await search('  FIRST-Party ');
  assert.equal(rows().length, 1);
  assert.match(rows()[0].querySelector('[aria-haspopup="dialog"]').textContent, /src\/main.rs:102/);
  assert.equal(rows()[0].querySelector('a[href^="#/layers/"]').textContent, 'Show in Layers');
  await search('');
  assert.equal(rows().length, 100);
});

test('Issues links and searches by document id independently of the message', async (t) => {
  const issue = {
    ...finding,
    rule: 'docs',
    line: null,
    firm: true,
    message: 'Document needs review.',
    hint: 'Review and save.',
  };
  const review = { ...issue, document: 'graph/concepts' };
  const located = { ...review, line: 1, document: 'other' };
  await show(t, { data: [issue, located, review, { ...review, path: 'other.rs' }] });
  const ordinary = document.querySelector('article');
  assert.match(ordinary.textContent, /Cannot suppress/);
  assert.equal(ordinary.querySelectorAll('a[href^="#/docs"]').length, 0);
  assert.match(preview().textContent, /Cannot suppress Document needs review/);
  assert.equal(preview().querySelectorAll('a').length, 0);

  await search('GRAPH/concepts');
  const rows = document.querySelectorAll('article');
  assert.equal(rows.length, 1);
  assert.match(document.querySelector('h3').textContent, /2 issues/);
  assert.match(rows[0].querySelector('summary').textContent, /2 tracked files/);
  assert.equal(rows[0].querySelector('details').open, false);
  await act(async () => rows[0].querySelector('summary').click());
  const files = [...rows[0].querySelectorAll('a[href^="#/layers/"]')];
  assert.deepEqual(
    files.map((link) => link.textContent),
    [issue.path, 'other.rs'],
  );
  const links = rows[0].querySelectorAll('a[href^="#/docs"]');
  assert.equal(links.length, 1);
  assert.equal(links[0].getAttribute('href'), '#/docs/documents/graph/concepts');
  assert.equal(links[0].getAttribute('aria-label'), 'Review graph/concepts');
  assert.equal(links[0].textContent, 'graph/concepts');
  await search('other.rs');
  assert.match(document.querySelector('summary').textContent, /1 tracked file changed/);
  assert.equal(document.querySelectorAll('article li').length, 1);
});

test('a check error never masquerades as an empty report', async (t) => {
  await show(t, { error: 'Could not read the project' });
  assert.match(document.querySelector('[role="alert"]').textContent, /Could not read/);
  assert.equal(document.querySelector('h3'), null);
});

test('a firm finding keeps its warning when opening code from the keyboard', async (t) => {
  const target = 'src/header.tsx:1';
  t.mock.method(transport, 'fetch', async () =>
    Response.json({
      files: [
        {
          path: 'src/header.tsx',
          items: [
            {
              target,
              role: 'selected',
              line: 1,
              revision: finding.revision,
              source: 'return <h2>Title</h2>;',
            },
          ],
        },
      ],
    }),
  );
  await show(t, { data: [{ ...finding, path: 'src/header.tsx', firm: true, line: 1 }] });
  const button = preview();
  assert.match(button.getAttribute('aria-label'), /Cannot suppress/);
  button.focus();
  await act(async () => button.click());
  await waitFor(() => document.querySelector('[role=dialog] samp'));
  assert.match(document.querySelector('[role=dialog]').textContent, /Cannot suppress/);
  assert.equal(document.querySelector('samp .hljs-name').textContent, 'h2');
  assert.equal(
    document.querySelector('pre').getAttribute('aria-description'),
    'Highlighted line 1: return <h2>Title</h2>;',
  );
  await act(async () => {
    close().dispatchEvent(new window.KeyboardEvent('keydown', { key: 'Escape', bubbles: true }));
  });
  assert.equal(document.querySelector('[role=dialog]'), null);
  assert.ok(document.activeElement === button, 'focus returns to the issue');
});

async function waitFor(find) {
  for (let attempt = 0; attempt < 100 && !find(); attempt++) {
    await act(async () => new Promise((resolve) => setTimeout(resolve, 10)));
  }
  assert.ok(find(), document.body.textContent.slice(-350));
}

const preview = () => document.querySelector('article [aria-haspopup="dialog"]');
const close = () => document.querySelector('[aria-label="Close preview"]');

test('a click reads only the chosen line window, highlights it and keeps the list in place', async (t) => {
  const requests = [];
  const source = 'fn check() {\n    emit("<script>");\n}';
  const target = 'src/main.rs:14';
  t.mock.method(transport, 'fetch', async (request) => {
    requests.push([new URL(request.url).pathname, await request.json()]);
    return Response.json({
      files: [
        {
          path: finding.path,
          items: [{ target, line: 13, source, revision: finding.revision, role: 'selected' }],
        },
      ],
    });
  });
  await show(t, { data: [finding, { ...finding, path: '.', line: null }] });
  assert.deepEqual(requests, []);
  assert.equal(document.querySelectorAll('article [aria-haspopup="dialog"]').length, 1);
  await act(async () => preview().click());
  await waitFor(() => document.querySelector('[role=dialog] samp'));
  assert.deepEqual(requests, [
    ['/api/selections', { code_expand: { targets: [target], context: 8 } }],
  ]);
  const dialog = document.querySelector('[role=dialog]');
  assert.equal(dialog.querySelector('samp').textContent, source);
  const link = dialog.querySelector('a[href^="#/docs/annotations/new"]');
  assert.deepEqual(Object.fromEntries(new URLSearchParams(link.hash.split('?')[1])), {
    path: finding.path,
    start_line: '14',
    end_line: '14',
    source_revision: finding.revision,
  });
  assert.equal(dialog.querySelector('script'), null);
  const code = dialog.querySelector('pre');
  assert.equal(code.getAttribute('role'), 'group');
  assert.equal(code.getAttribute('aria-label'), target);
  assert.equal(code.getAttribute('aria-description'), 'Highlighted line 14:     emit("<script>");');
  assert.equal(code.textContent, '13\n14\n15' + source);
  assert.equal(dialog.querySelector('mark').getAttribute('data-line'), '14');
  assert.equal(dialog.querySelector('mark').getAttribute('aria-hidden'), 'true');
  assert.equal(dialog.querySelector('pre b').textContent, '13\n14\n15');
  await act(async () => close().click());
  assert.equal(document.querySelector('[role=dialog]'), null);
  assert.equal(window.location.hash, '#/issues');
  assert.equal(document.querySelectorAll('article').length, 2);
});

test('a changed file cannot highlight an old line, rechecking dismisses the preview', async (t) => {
  const retry = t.mock.fn();
  const target = 'src/main.rs:14';
  t.mock.method(transport, 'fetch', async () =>
    Response.json({
      files: [
        {
          path: finding.path,
          items: [{ target, line: 14, revision: 'updated', source: 'moved()', role: 'selected' }],
        },
      ],
    }),
  );
  await show(t, { data: [finding] }, retry);
  const button = preview();
  button.focus();
  await act(async () => button.click());
  await waitFor(() => document.querySelector('[role=dialog] [role=alert], [role=dialog] samp'));
  const dialog = document.querySelector('[role=dialog]');
  assert.match(dialog.textContent, /file changed/i);
  assert.equal(dialog.querySelector('samp,mark,a[href^="#/docs/annotations"]'), null);
  const recheck = dialog.querySelector('[role=alert] button');
  assert.equal(recheck.textContent, 'Recheck');
  await act(async () => recheck.click());
  assert.equal(retry.mock.calls.length, 1);
  assert.equal(document.querySelector('[role=dialog]'), null);
  await act(async () => new Promise(requestAnimationFrame));
  assert.ok(document.activeElement === button, 'a surviving trigger keeps focus');
});

test('a preview must actually include the requested line, even when the revision matches', async (t) => {
  const { sourceContext } = await vite.ssrLoadModule('/src/api/findings.ts');
  const target = 'src/main.rs:14';
  let item;
  t.mock.method(transport, 'fetch', async () => Response.json({ files: [{ items: [item] }] }));
  const read = () => sourceContext(finding, new AbortController().signal);
  const valid = { target, line: 14, revision: finding.revision, source: 'return;\n' };
  for (const invalid of [
    { line: 15 },
    { line: 13 },
    { line: 13.5 },
    { line: 0 },
    { source: '' },
    { target: 'src/main.rs:12' },
  ]) {
    item = { ...valid, ...invalid };
    await assert.rejects(read, /No source available/, JSON.stringify(invalid));
  }
  item = { ...valid, line: 13, source: 'return;\r\n\r\n' };
  assert.deepEqual(await read(), item);
});

test('source uses the full phone viewport and keeps long lines in the scroller', async (t) => {
  const { innerWidth: width, innerHeight: height } = window;
  window.happyDOM.setViewport({ width: 375, height: 667 });
  t.after(() => window.happyDOM.setViewport({ width, height }));
  const matchMedia = window.matchMedia.bind(window);
  const media = matchMedia('(max-width: 600px)');
  t.mock.method(window, 'matchMedia', (query) =>
    query === media.media ? media : matchMedia(query),
  );
  const source = 'value '.repeat(600);
  const target = 'src/main.rs:14';
  t.mock.method(transport, 'fetch', async () =>
    Response.json({
      files: [{ items: [{ target, source, line: 14, revision: finding.revision }] }],
    }),
  );
  await show(t, { data: [finding] });
  await act(async () => preview().click());
  await waitFor(() => document.querySelector('samp'));
  const dialog = document.querySelector('[role=dialog]');
  assert.ok(dialog.classList.contains('MuiDialog-paperFullScreen'));
  const scroller = dialog.querySelector('pre');
  assert.equal(scroller.tabIndex, 0);
  assert.equal(scroller.querySelector('samp').textContent, source);
  assert.ok(
    scroller.querySelector('samp').parentNode === scroller.querySelector('mark').parentNode,
  );
  assert.ok(scroller.querySelector('samp').parentNode !== scroller);
  await act(async () => {
    window.happyDOM.setViewport({ width: 1280, height: 800 });
    // happy-dom updates .matches without delivering a change event.
    media.dispatchEvent(new window.Event('change'));
  });
  assert.ok(
    !document.querySelector('[role=dialog]').classList.contains('MuiDialog-paperFullScreen'),
  );
  assert.equal(transport.fetch.mock.calls.length, 1);
});

test('a location without a verified file keeps its navigation link and no code action', async (t) => {
  await show(t, { data: [{ ...finding, revision: undefined }] });
  assert.ok(!preview());
  assert.equal(
    document.querySelector('article a[href^="#/layers/"]').textContent,
    'src/main.rs:14',
  );
});

test('a Layers issue opens source without changing the selected file', async (t) => {
  const { Problems } = await vite.ssrLoadModule('/src/pages/layers/_components/panel/problem.tsx');
  const root = createRoot(document.body);
  const selected = t.mock.fn();
  const recheck = t.mock.fn();
  const target = 'src/main.rs:14';
  const item = { target, line: 13, source: 'first()\nfocus()\nlast()', revision: finding.revision };
  t.mock.getter(window.HTMLElement.prototype, 'clientHeight', () => 300);
  t.mock.method(transport, 'fetch', async () => Response.json({ files: [{ items: [item] }] }));
  t.after(() => act(async () => root.unmount()));
  await act(async () => {
    root.render(
      createElement(Problems, {
        problems: [finding, { ...finding, path: 'other.rs' }],
        files: [{ path: finding.path }],
        skipped: [],
        onSelect: selected,
        recheck,
      }),
    );
  });
  assert.equal(document.querySelectorAll('.problem').length, 1);
  const open = document.querySelector('.problem [aria-haspopup="dialog"]');
  await act(async () => open.click());
  await waitFor(() => document.querySelector('[role=dialog] samp'));
  assert.equal(document.querySelector('mark').getAttribute('data-line'), '14');
  assert.equal(document.querySelector('samp').textContent, item.source);
  assert.equal(
    document.querySelector('pre').getAttribute('aria-description'),
    'Highlighted line 14: focus()',
  );
  await act(async () => close().click());
  assert.equal(selected.mock.calls.length, 0);
  assert.equal(recheck.mock.calls.length, 0);
  await act(async () => document.querySelector('.problem button').click());
  assert.deepEqual(selected.mock.calls[0].arguments, [finding.path]);
  assert.equal(transport.fetch.mock.calls.length, 1);
});

test('a Go preview highlights keywords, an unknown extension stays readable', async (t) => {
  const content = 'func price() int { return 2 }';
  t.mock.method(transport, 'fetch', async (request) => {
    const {
      code_expand: {
        targets: [target],
      },
    } = await request.json();
    return Response.json({
      files: [{ items: [{ target, line: 14, source: content, revision: finding.revision }] }],
    });
  });
  await show(t, { data: ['invoice.go', 'unknown.ext'].map((path) => ({ ...finding, path })) });
  const [go, other] = document.querySelectorAll('article [aria-haspopup=dialog]');
  await act(async () => go.click());
  await waitFor(() => document.querySelector('samp'));
  assert.equal(document.querySelector('samp .hljs-keyword')?.textContent, 'func');
  await act(async () => close().click());
  await act(async () => other.click());
  await waitFor(() => document.querySelector('samp'));
  assert.equal(document.querySelector('samp').textContent, content);
  assert.equal(document.querySelector('samp span'), null);
});

test('spec issues use the checked spec without opening ignored files to code search', async (t) => {
  const requests = [];
  const lines = Array.from({ length: 17 }, (_, i) => `rule ${i + 1}`);
  t.mock.method(transport, 'fetch', async (request) => {
    requests.push(new URL(request.url).pathname);
    return Response.json({ spec: lines.join('\r\n'), specRevision: finding.revision });
  });
  await show(t, { data: [{ ...finding, rule: 'spec', path: 'stopslop/stopslop.spec' }] });
  await act(async () => preview().click());
  await waitFor(() => document.querySelector('[role=dialog] samp, [role=dialog] [role=alert]'));
  assert.deepEqual(requests, ['/api/architecture']);
  assert.equal(document.querySelector('samp').textContent, lines.slice(5).join('\n'));
  assert.equal(document.querySelector('mark').getAttribute('data-line'), '14');
  assert.ok(document.querySelector('article a[href="#/rules/source/14"]'));
  assert.ok(document.querySelector('article a[href="#/rules/source/8"]'));
});

test('closing an unfinished preview aborts it, and an absent source stays local to its dialog', async (t) => {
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
  await show(t, { data: [finding] });
  await act(async () => preview().click());
  await waitFor(() => signal);
  assert.match(document.querySelector('[role=dialog] [role=status]').textContent, /Loading source/);
  await act(async () => close().click());
  assert.equal(signal.aborted, true);
  await act(async () => preview().click());
  await waitFor(() => document.querySelector('[role=dialog] [role=alert]'));
  assert.match(document.querySelector('[role=dialog] [role=alert]').textContent, /Source moved/);
  assert.equal(document.querySelector('article [role=alert]'), null);
});

test('a blank target line is described without inserting text into the source', async (t) => {
  const item = {
    target: 'src/main.rs:14',
    line: 13,
    source: 'first()\r\n\r\n',
    revision: finding.revision,
  };
  t.mock.method(transport, 'fetch', async () => Response.json({ files: [{ items: [item] }] }));
  await show(t, { data: [finding] });
  await act(async () => preview().click());
  await waitFor(() => document.querySelector('samp'));
  assert.equal(
    document.querySelector('pre').getAttribute('aria-description'),
    'Highlighted line 14 is blank',
  );
  assert.equal(document.querySelector('samp').textContent, 'first()\r\n');
});

test('Recheck focuses search while Issues and Layers replace their findings', async (t) => {
  const { Root } = await vite.ssrLoadModule('/src/root.tsx');
  const root = createRoot(document.body);
  t.after(() => act(async () => root.unmount()));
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
    '/api/selections': { files: [{ items: [{ target: 'src/main.rs:14', revision: 'changed' }] }] },
  };
  t.mock.method(transport, 'fetch', async (request) =>
    Response.json(await data[new URL(request.url).pathname]),
  );

  async function checkFocus(trigger) {
    await waitFor(trigger);
    const button = trigger();
    const search = document.querySelector('input[type=search]');
    button.focus();
    await act(async () => button.click());
    const recheck = () => document.querySelector('[role=dialog] [role=alert] button');
    await waitFor(recheck);
    const next = Promise.withResolvers();
    data['/problems.json'] = next.promise;
    await act(async () => {
      recheck().focus();
      recheck().click();
    });
    assert.equal(button.isConnected, false);
    await waitFor(() => document.activeElement === search);
    next.resolve(report);
    await waitFor(trigger);
    assert.ok(document.activeElement === search);
  }

  await act(async () => root.render(createElement(Root)));
  await checkFocus(preview);
  await act(async () => document.querySelector('nav a[title=Layers]').click());
  await checkFocus(() => document.querySelector('.problem [aria-haspopup=dialog]'));
});
