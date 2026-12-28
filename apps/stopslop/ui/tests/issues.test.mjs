import assert from 'node:assert/strict';
import { test } from 'node:test';
import { Window } from 'happy-dom';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { runnerImport } from 'vite';

const config = { resolve: { alias: { '@': process.cwd() + '/src' } } };
const {
  module: { Findings },
} = await runnerImport('./src/pages/issues/page.tsx', config);
const {
  module: { Overview },
} = await runnerImport('./src/pages/overview/page.tsx', config);

async function checks(t) {
  const original = globalThis.Request;
  globalThis.Request = class extends original {
    constructor(input, options) {
      super(typeof input === 'string' ? new URL(input, 'http://localhost') : input, options);
    }
  };
  t.after(() => {
    globalThis.Request = original;
  });
  let report;
  t.mock.method(globalThis, 'fetch', async () => Response.json(report));
  const {
    module: { check },
  } = await runnerImport('./src/api/read.ts');
  return (body) => {
    report = body;
    return check(new AbortController().signal);
  };
}

const issues = ['First issue', 'Second issue'].map((message, index) => ({
  message,
  rule: 'scope',
  path: 'src/main.rs',
  line: index + 1,
  spec: 4,
  hint: null,
  firm: index === 0,
}));

test('automatic checks return every finding and preserve skipped rules', async (t) => {
  const check = await checks(t);
  const unasked = ['program'];
  const review = { ...issues[0], rule: 'docs', document: 'graph/concepts' };
  for (const findings of [[], issues, [review], [{ ...issues[0], revision: 'ab'.repeat(32) }]]) {
    assert.deepEqual(await check({ findings, unasked }), { problems: findings, unasked });
  }
});

test('malformed reports fail the check instead of displaying incomplete findings', async (t) => {
  const check = await checks(t);
  await assert.rejects(check(null), /Invalid findings/);
  for (const findings of [
    undefined,
    null,
    {},
    [null],
    [issues[0], { ...issues[1], firm: 'no' }],
    [{ ...issues[0], revision: 'old' }],
    [{ ...issues[0], revision: null }],
    [{ ...issues[0], document: null }],
    [{ ...issues[0], document: 42 }],
    [{ ...issues[0], document: ' ' }],
  ]) {
    await assert.rejects(check({ findings, unasked: [] }), /Invalid findings/);
  }
  for (const unasked of [undefined, 'program', [null]]) {
    await assert.rejects(check({ findings: issues, unasked }), /Invalid skipped rules/);
  }
});

test('issues and overview count both findings for the same file and rule', (t) => {
  const window = new Window();
  t.after(() => window.happyDOM.close());
  const { body } = window.document;
  const props = {
    arch: { data: { spec: 'project', locked: true } },
    problems: { data: issues },
    skipped: ['program'],
    repo: {
      data: { files: [{ path: 'src/main.rs', layer: 'app', test: false }], layers: ['app'] },
    },
    tools: { data: [] },
  };
  body.innerHTML = renderToStaticMarkup(createElement(Findings, props));
  assert.equal(body.querySelector('h3').textContent, '2 issues');
  const rows = body.querySelectorAll('article');
  assert.equal(rows.length, 2);
  assert.match(rows[0].textContent, /Cannot suppress First issue/);
  assert.match(rows[1].textContent, /Second issue/);
  assert.doesNotMatch(rows[1].textContent, /Cannot suppress/);
  assert.match(body.querySelector('[role="alert"]').textContent, /program/);
  assert.equal(body.querySelector('[role="tab"]'), null);

  body.innerHTML = renderToStaticMarkup(createElement(Overview, props));
  assert.equal(body.querySelector('.metrics a[href="#/issues"] b').textContent, '2');
  assert.equal(body.querySelector('.row code').textContent, 'scope');
  assert.equal(body.querySelector('.row b').textContent, '2');
  assert.equal(body.querySelector('a[href^="#/issues/"]'), null);
});

test('a single finding uses the singular issue heading', () => {
  const props = { arch: {}, problems: { data: [issues[0]] }, skipped: [] };
  assert.match(renderToStaticMarkup(createElement(Findings, props)), /<h3>1 issue<\/h3>/);
});
