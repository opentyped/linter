import assert from 'node:assert/strict';
import { test } from 'node:test';
import { Window } from 'happy-dom';
import { act, createElement, StrictMode } from 'react';
import { runnerImport } from 'vite';

const {
  module: { useResource },
} = await runnerImport('./src/store/app.ts');

function Probe({ load, version, enabled, lifetime }) {
  const result = useResource(load, version, enabled, lifetime);
  return result.data ?? result.error ?? 'pending';
}

async function workspace(t) {
  const window = new Window();
  Object.assign(globalThis, { window, document: window.document, IS_REACT_ACT_ENVIRONMENT: true });
  const { createRoot } = await import('react-dom/client');
  const root = createRoot(document.body);
  t.after(async () => {
    await act(() => root.unmount());
    await window.happyDOM.close();
    delete globalThis.window;
    delete globalThis.document;
    delete globalThis.IS_REACT_ACT_ENVIRONMENT;
  });
  const calls = [];
  function load(signal) {
    const pending = Promise.withResolvers();
    calls.push({ ...pending, signal });
    return pending.promise;
  }
  async function show(options = {}) {
    const props = { version: 1, enabled: true, load, ...options };
    await act(() => root.render(createElement(StrictMode, null, createElement(Probe, props))));
    await act(() => new Promise((resolve) => window.setTimeout(resolve, 0)));
    return document.body.textContent;
  }
  return { show, calls, load, root };
}

test('reopening a project page hides its old map and ignores a superseded result', async (t) => {
  const { show, calls } = await workspace(t);
  await show();
  assert.equal(calls.length, 1);
  await act(async () => calls[0].resolve('old'));
  assert.equal(document.body.textContent, 'old');
  await show({ enabled: false });
  assert.equal(await show(), 'pending');
  assert.equal(await show({ version: 2 }), 'pending');
  assert.equal(calls[1].signal.aborted, true);
  await act(async () => calls[2].resolve('current'));
  await act(async () => calls[1].resolve('late'));
  assert.equal(document.body.textContent, 'current');
});

test('a resource rejected with no message still reports a visible failure', async (t) => {
  const { show, calls } = await workspace(t);
  assert.equal(await show(), 'pending');
  await act(async () => calls[0].reject('  '));
  assert.equal(document.body.textContent, 'Unable to load data.');
});

test("session resources retry errors and reuse only the same loader's successful result", async (t) => {
  const { show, calls, load } = await workspace(t);
  const lifetime = 'session';
  await show({ lifetime });
  await act(async () => calls[0].reject('offline'));
  assert.equal(document.body.textContent, 'offline');
  assert.equal(await show({ lifetime, version: 2 }), 'pending');
  await act(async () => calls[1].resolve('tools'));
  assert.equal(await show({ lifetime, version: 3 }), 'tools');
  assert.equal(calls.length, 2);
  assert.equal(await show({ lifetime, load: (signal) => load(signal) }), 'pending');
  await show({ enabled: false });
  assert.equal(calls[2].signal.aborted, true);
});

function relativeRequests(t) {
  const { Request, fetch } = globalThis;
  t.after(() => Object.assign(globalThis, { Request, fetch }));
  globalThis.Request = class extends Request {
    constructor(input, options) {
      super(typeof input === 'string' ? new URL(input, 'http://localhost') : input, options);
    }
  };
}

test('project reads forward cancellation through the HTTP client', async (t) => {
  relativeRequests(t);
  const requests = [];
  globalThis.fetch = async (request) => {
    requests.push(request);
    return Response.json({});
  };
  const { module: api } = await runnerImport('./src/api/http.ts');
  const controller = new AbortController();
  const loaders = [
    api.getMap,
    api.getProblems,
    api.getArchitecture,
    api.listTools,
    api.listTemplates,
  ];
  await Promise.all(loaders.map((load) => load(controller.signal)));
  assert.equal(requests.length, loaders.length);
  controller.abort();
  for (const request of requests) {
    assert.equal(request.signal.aborted, true, request.url);
    assert.equal(request.cache, 'no-store');
  }
});

test('retry refreshes the requested run and ignores late details for the same ID', async (t) => {
  const { root } = await workspace(t);
  relativeRequests(t);
  const reads = [];
  globalThis.fetch = async (request) => {
    const path = new URL(request.url).pathname;
    if (path === '/api/runs') return Response.json([{ id: 8 }]);
    assert.equal(path, '/api/runs/7');
    const response = Promise.withResolvers();
    reads.push(response);
    return response.promise;
  };
  const {
    module: { useHistory },
  } = await runnerImport('./src/_components/studio/history.ts', {
    resolve: { alias: { '@': process.cwd() + '/src' } },
  });
  let state;
  function History() {
    state = useHistory(true, 7);
    return state.error ?? state.data?.request ?? 'loading';
  }
  await act(async () => root.render(createElement(History)));
  await act(async () =>
    reads[0].resolve(
      Response.json(
        {
          kind: 'not_found',
          reason: 'missing_run',
          message: 'Missing #7',
          details: { metadata: { run: '7', latest: '8' } },
        },
        { status: 404 },
      ),
    ),
  );
  assert.equal(document.body.textContent, 'Missing #7');
  assert.equal(state.missing.latest, 8);
  assert.equal(state.id, 7);
  await act(async () => state.refresh());
  assert.equal(reads.length, 2);
  assert.equal(state.missing, undefined);
  assert.equal(document.body.textContent, 'loading');
  await act(async () => state.refresh());
  assert.equal(reads.length, 3);
  await act(async () => reads[2].resolve(Response.json({ id: 7, request: 'updated' })));
  await act(async () => reads[1].resolve(Response.json({ id: 7, request: 'late' })));
  assert.equal(document.body.textContent, 'updated');
});
