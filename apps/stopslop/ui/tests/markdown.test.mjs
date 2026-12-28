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
after(() => window.happyDOM.close());
const { createRoot } = await import('react-dom/client');
const { EditorView } = await import('@codemirror/view');
const {
  module: { default: Editor },
} = await runnerImport('./src/_components/markdown/editor.tsx');

async function mount(t, source) {
  const root = createRoot(document.body);
  t.after(async () => {
    await act(() => root.unmount());
  });
  const changes = [];
  const show = (value, readOnly = false) =>
    act(async () => {
      root.render(
        createElement(Editor, {
          value,
          readOnly,
          label: 'Source',
          onChange: (text) => changes.push(text),
        }),
      );
    });
  await show(source);
  const view = EditorView.findFromDOM(document.querySelector('.cm-content'));
  assert.ok(view);
  const edit = (changes) =>
    act(async () => {
      view.dispatch({ changes });
    });
  const click = (title) =>
    act(async () => document.querySelector('button[title="' + title + '"]').click());
  return { show, view, edit, click, changes };
}

test('text after a fence leaves the code block open', async (t) => {
  const { syntaxTree } = await import('@codemirror/language');
  const { view } = await mount(t, '~~~rs\n~~~ still code\n# inside\n~~~~  \n# outside');
  const tree = syntaxTree(view.state);
  const token = (line) => tree.resolveInner(view.state.doc.line(line).from + 1).name;
  assert.equal(token(3), 'monospace');
  assert.equal(token(5), 'heading');
});

test('an unchanged refresh keeps the original separators and undo history', async (t) => {
  const source = 'α  \r\nb\nc\rd\r\n';
  const { show, view, edit, click, changes } = await mount(t, source);
  await edit({ from: 0, insert: '!' });
  assert.deepEqual(changes, ['!' + source]);
  await show(changes.at(-1), true);
  await show(changes.at(-1));
  await click('Undo');
  assert.equal(changes.at(-1), source);
  await click('Redo');
  assert.equal(changes.at(-1), '!' + source);
  await show('new');
  await click('Undo');
  assert.equal(view.state.doc.toString(), 'new');
  await edit({ from: 3, insert: '\nline' });
  assert.equal(changes.at(-1), 'new\nline');
});

test('formatting, line edits and undo preserve mixed Markdown', async (t) => {
  const { view, edit, click, changes } = await mount(t, 'a\r\nb\nc');
  await act(async () => view.dispatch({ selection: { anchor: 0, head: view.state.doc.length } }));
  await click('Bold');
  assert.equal(changes.at(-1), '**a\r\nb\nc**');
  assert.equal(
    view.state.sliceDoc(view.state.selection.main.from, view.state.selection.main.to),
    'a\nb\nc',
  );
  await edit({ from: 3, to: 6, insert: '\n' });
  assert.equal(changes.at(-1), '**a\r\nc**');
  await click('Undo');
  assert.equal(changes.at(-1), '**a\r\nb\nc**');
  await click('Redo');
  assert.equal(changes.at(-1), '**a\r\nc**');
});

test('uniform CRLF uses logical positions for formatting and inserted breaks', async (t) => {
  const { view, edit, click, changes } = await mount(t, 'a\r\nb');
  await act(async () => view.dispatch({ selection: { anchor: 2 } }));
  await click('Link');
  assert.equal(changes.at(-1), 'a\r\n[](https://)b');
  assert.equal(view.state.selection.main.head, 3);
  await edit({ from: 3, insert: 'x\ny' });
  assert.equal(changes.at(-1), 'a\r\n[x\r\ny](https://)b');
});

test('changes at multiple positions retain intermediate separators and undo together', async (t) => {
  const source = 'a\r\nb\nc\rd';
  const { edit, changes, click } = await mount(t, source);
  await edit([
    { from: 1, insert: '\ninsert' },
    { from: 5, to: 6, insert: '!' },
  ]);
  assert.equal(changes.at(-1), 'a\r\ninsert\r\nb\nc!d');
  await click('Undo');
  assert.equal(changes.at(-1), source);
});
