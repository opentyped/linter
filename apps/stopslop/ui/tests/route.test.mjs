import assert from 'node:assert/strict';
import { test } from 'node:test';
import { Window } from 'happy-dom';
import { act, createElement } from 'react';
import { MemoryRouter, useNavigate } from 'react-router';
import { runnerImport } from 'vite';

test('selecting a document replaces history and keeps the editor session', async (t) => {
  const window = new Window({ url: 'http://localhost/' });
  Object.assign(globalThis, { window, document: window.document, IS_REACT_ACT_ENVIRONMENT: true });
  const { createRoot } = await import('react-dom/client');
  const {
    module: { useRoute, useReplace },
  } = await runnerImport('./src/route.ts');
  const root = createRoot(document.body);
  t.after(async () => {
    await act(() => root.unmount());
    await window.happyDOM.close();
  });
  let route, replace, navigate;
  function Probe() {
    route = useRoute();
    replace = useReplace();
    navigate = useNavigate();
    return null;
  }
  await act(() =>
    root.render(
      createElement(
        MemoryRouter,
        { initialEntries: ['/workflows/run:1/2', '/docs/sdk%2Fconcepts'] },
        createElement(Probe),
      ),
    ),
  );
  assert.equal(route.detail, 'sdk/concepts');
  const session = route.session;
  await act(() => replace('/docs/sdk%2Frequirements'));
  assert.equal(route.detail, 'sdk/requirements');
  assert.equal(route.session, session);
  const stale = replace;
  await act(() => navigate(-1));
  assert.equal(route.section, 'workflows');
  assert.equal(route.detail, 'run:1/2');
  await act(() => navigate(1));
  await act(() => stale('/docs/late'));
  assert.equal(route.detail, 'sdk/requirements');
});
