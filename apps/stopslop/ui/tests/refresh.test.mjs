import assert from 'node:assert/strict';
import { test } from 'node:test';
import { act, createElement, StrictMode } from 'react';
import { runnerImport } from 'vite';
import { mountHistory } from './run-history.mjs';
import { click, reviewRun, setup, summary, until } from './studio.mjs';

const renderComponent = await setup();

const {
  module: { useResource },
} = await runnerImport('./src/store/app.ts');

function Probe({ load, version, enabled, lifetime }) {
  const result = useResource(load, version, enabled, lifetime);
  return result.data ?? result.error ?? 'pending';
}

function workspace(t) {
  const render = renderComponent(t, StrictMode);
  const calls = [];
  function load(signal) {
    const pending = Promise.withResolvers();
    calls.push({ ...pending, signal });
    return pending.promise;
  }
  async function show(options = {}) {
    const props = { version: 1, enabled: true, load, ...options };
    await render({ children: createElement(Probe, props) });
    await act(() => new Promise((resolve) => window.setTimeout(resolve, 0)));
    return document.body.textContent;
  }
  return { show, calls, load };
}

test('reopening a project page hides its old map and ignores a superseded result', async (t) => {
  const { show, calls } = workspace(t);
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
  const { show, calls } = workspace(t);
  assert.equal(await show(), 'pending');
  await act(async () => calls[0].reject('  '));
  assert.equal(document.body.textContent, 'Unable to load data.');
});

test("session resources retry errors and reuse only the same loader's successful result", async (t) => {
  const { show, calls, load } = workspace(t);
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

test('project reads forward cancellation through the HTTP client', async (t) => {
  const requests = [];
  t.mock.method(globalThis, 'fetch', async (request) => {
    requests.push(request);
    return Response.json({});
  });
  const { module: api } = await runnerImport('./src/api/http.ts');
  const controller = new AbortController();
  const loaders = [
    api.getMap,
    api.getProblems,
    api.getArchitecture,
    api.listTools,
    api.listTemplates,
    (signal) => api.getTemplateComparison('note', signal),
    (signal) => api.getDescription('workflow_start', signal),
    api.listAnnotations,
    api.listUnavailable,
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
  const { run, brief } = reviewRun();
  const reads = [];
  const { select } = await mountHistory(t, renderComponent, run.id, async (path) => {
    if (path === '/api/runs')
      return Response.json([summary({ ...run, id: 8, request: 'Latest run' })]);
    if (path === '/api/assignments/dialog-7/brief') return brief;
    assert.equal(path, '/api/runs/7');
    const response = Promise.withResolvers();
    reads.push(response);
    return response.promise;
  });
  await until(() => reads.length && document.body.textContent.includes('Latest run'));
  await act(async () =>
    reads[0].resolve(
      Response.json(
        {
          kind: 'not_found',
          message: 'Missing #7',
        },
        { status: 404 },
      ),
    ),
  );
  assert.equal(document.querySelector('[role=alert]').textContent, 'Missing #7');
  assert.equal(document.querySelector('button[aria-current=true]'), null);

  await click('Refresh status');
  await until(() => reads.length === 2);
  assert.equal(document.querySelector('[role=alert]'), null);
  assert.match(document.body.textContent, /Loading run…/);
  await click('Refresh status');
  await until(() => reads.length === 3);
  await act(async () => reads[2].resolve(Response.json({ ...run, request: 'Updated request' })));
  await act(async () => reads[1].resolve(Response.json({ ...run, request: 'Late request' })));
  assert.equal(document.querySelector('h2').textContent, 'dialogs · #7');
  assert.match(document.body.textContent, /Updated request/);
  assert.doesNotMatch(document.body.textContent, /Late request|Missing #7/);
  assert.equal(select.mock.callCount(), 0);
});
