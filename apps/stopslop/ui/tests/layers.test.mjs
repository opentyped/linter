import assert from 'node:assert/strict';
import { test } from 'node:test';
import { Window } from 'happy-dom';
import { act, createElement } from 'react';
import { MemoryRouter } from 'react-router';
import { runnerImport } from 'vite';

test('Layers shows firm findings in scope and keeps check errors visible during search', async (t) => {
  const window = new Window({ url: 'http://localhost/#/layers' });
  const { document } = window;
  Object.assign(globalThis, {
    window,
    document,
    IS_REACT_ACT_ENVIRONMENT: true,
    HTMLElement: window.HTMLElement,
    ResizeObserver: window.ResizeObserver,
    cancelAnimationFrame: window.cancelAnimationFrame,
    getComputedStyle: window.getComputedStyle,
    OffscreenCanvas: class {
      getContext() {
        return { fillRect() {}, getImageData: () => ({ data: [0, 0, 0, 255] }) };
      }
    },
  });
  // Give the virtualized list a visible viewport in happy-dom.
  Object.defineProperty(window.HTMLElement.prototype, 'clientHeight', { value: 300 });
  const { createRoot } = await import('react-dom/client');
  const {
    module: { Look },
  } = await runnerImport('./src/pages/layers/page.tsx', {
    resolve: { alias: { '@': process.cwd() + '/src' } },
  });
  const {
    module: { repository },
  } = await runnerImport('./src/api/read.ts');
  const root = createRoot(document.body);
  t.after(async () => {
    await act(() => root.unmount());
    await window.happyDOM.close();
  });
  const files = ['a.rs', 'b.rs'].map((path) => ({ path, lines: 1, places: [], cluster: null }));
  const repo = repository({ name: 'project', files, ties: [], layers: [] });
  const problems = files.map(({ path }, i) => ({
    path,
    line: null,
    rule: 'scope',
    spec: 4,
    message: 'Wrong layer',
    hint: null,
    firm: i === 0,
  }));
  const show = (props) =>
    act(async () => {
      const view = createElement(Look, {
        repo,
        problems,
        skipped: ['program'],
        address: '',
        ...props,
      });
      root.render(createElement(MemoryRouter, null, view));
    });
  const text = (selector) => document.querySelector(selector).textContent;
  await show();
  const openIssues = () => act(async () => document.querySelector('header button.issues').click());
  assert.equal(document.querySelector('aside'), null);
  await openIssues();
  assert.equal(text('.fill h2'), '2 issues (partial)');
  const rows = document.querySelectorAll('.problem');
  assert.equal(rows.length, 2);
  assert.match(rows[0].textContent, /Cannot suppress Wrong layer/);
  assert.doesNotMatch(rows[1].textContent, /Cannot suppress/);
  await act(async () => {
    document
      .querySelector('aside h2')
      .dispatchEvent(new window.KeyboardEvent('keydown', { key: 'Escape', bubbles: true }));
  });
  assert.equal(document.querySelector('aside'), null);
  await show({ address: 'a.rs' });
  assert.equal(text('.scoped h2'), '1 issue here (partial)');
  assert.equal(text('header button.issues'), '2 issues (partial)');

  const reviews = problems.map((p) => ({
    ...p,
    rule: 'docs',
    firm: true,
    document: 'graph/concepts',
  }));
  await show({ address: 'b.rs', problems: reviews });
  assert.equal(text('.problem button'), 'b.rs');
  assert.match(text('.problem'), /Review required/);
  assert.doesNotMatch(text('.problem'), /Cannot suppress/);
  assert.ok(document.querySelector('.problem a[href="#/rules/source/4"]'));
  assert.equal(text('.problem a[href="#/docs/documents/graph/concepts"]'), 'graph/concepts');

  await show({ problems: [problems[0]] });
  assert.equal(text('header button.issues'), '1 issue (partial)');
  await openIssues();
  assert.equal(text('.fill h2'), '1 issue (partial)');

  const input = document.querySelector('input[type="search"]');
  await act(async () => {
    Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value').set.call(
      input,
      'b.rs',
    );
    input.dispatchEvent(new window.Event('input', { bubbles: true }));
  });
  await show({ problems: null, problemError: 'Check failed' });
  assert.equal(text('.fill button'), 'b.rs');
  assert.equal(text('[role="alert"]'), 'Check failed');
  assert.doesNotMatch(document.body.textContent, /Checking…/);
  await act(async () => document.querySelector('.fill button').click());
  await show({ address: 'b.rs', problems: [{ ...problems[1], line: 1, revision: 'checked' }] });
  assert.equal(input.value, '');
  assert.equal(text('.scoped h2'), '1 issue here (partial)');
  assert.match(
    document.querySelector('.problem [aria-haspopup="dialog"]').getAttribute('aria-label'),
    /b.rs:1/,
  );
});
