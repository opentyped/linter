import assert from 'node:assert/strict';
import { after } from 'node:test';
import { Window } from 'happy-dom';
import { act, createElement } from 'react';
import { createServer } from 'vite';
import { installRequest } from './request.mjs';

// Keep Vite alive for lazy Markdown imports.
export async function studio() {
  const server = await createServer({
    configFile: false,
    server: { middlewareMode: true, hmr: false, ws: false, watch: null },
    resolve: { alias: { '@': process.cwd() + '/src' } },
  });
  after(() => server.close());
  return server;
}

// Install the DOM before loading React DOM, CodeMirror or the HTTP client.
export const bindings = {
  lead_review: 'review/merge',
  consent: 'review/consent',
  independent: 'draft/independent',
  draft_goal: 'draft/goal',
  propose_policy: 'draft/rules',
  review: ['package-review'],
};

export async function setup() {
  const window = new Window({ url: 'http://localhost/' });
  const { document } = window;
  Object.assign(globalThis, { window, document, IS_REACT_ACT_ENVIRONMENT: true });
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
  Object.defineProperty(globalThis, 'navigator', { value: window.navigator });
  after(installRequest(() => window.location.href));
  window.confirm = () => false;
  globalThis.confirm = (question) => window.confirm(question);
  globalThis.fetch = (request) => transport.fetch(request);
  after(() => window.happyDOM.close());
  const { createRoot } = await import('react-dom/client');
  return (t, Component) => {
    const node = document.body.appendChild(document.createElement('div'));
    const root = createRoot(node);
    t.after(async () => {
      await act(async () => root.unmount());
      node.remove();
    });
    return (props) => act(async () => root.render(createElement(Component, props)));
  };
}

const transport = {
  fetch() {
    throw new Error('Missing test API');
  },
};

export function api(t, respond) {
  const requests = [];
  const unexpected = [];
  t.mock.method(transport, 'fetch', async (request) => {
    const path = new URL(request.url).pathname;
    const body = request.body ? await request.json() : null;
    const call = [request.method, path, body];
    requests.push(call);
    const result = await respond(path, body, request.method);
    if (result === undefined) {
      unexpected.push(call);
      throw new Error('Unexpected request to ' + path);
    }
    return result instanceof Response ? result : Response.json(result);
  });
  t.after(() => assert.deepEqual(unexpected, []));
  return requests;
}

export const button = (name, container = document) =>
  [...container.querySelectorAll('button')].find(
    (b) => b.textContent === name || b.getAttribute('aria-label') === name,
  );

export function click(target) {
  const node = typeof target === 'string' ? button(target) : target;
  assert.ok(node, 'Expected ' + target);
  return act(async () => node.click());
}

function labelFor(name, index = 0) {
  const label = [...document.querySelectorAll('label, [id$="-label"]')].filter(
    (el) => el.textContent.replace(/\s*\*$/, '') === name,
  )[index];
  assert.ok(label, 'Missing field ' + name);
  return label;
}

export function field(name, index) {
  return document.getElementById(labelFor(name, index).htmlFor);
}

export function change(input, value, event = 'input') {
  return act(async () => {
    Object.getOwnPropertyDescriptor(Object.getPrototypeOf(input), 'value').set.call(input, value);
    input.dispatchEvent(new window.Event(event, { bubbles: true }));
  });
}

export function select(name, value, index) {
  return change(
    labelFor(name, index).parentElement.querySelector('input[aria-hidden=true]'),
    String(value),
    'change',
  );
}

export async function until(check) {
  for (let i = 0; i < 150 && !check(); i++)
    await act(async () => new Promise((resolve) => setTimeout(resolve, 10)));
  assert.ok(check(), document.body.textContent.slice(-350));
}

// One alternative has passed. The other is working on its second task.
export function reviewRun(id = 7) {
  const started_at = 1800000000000 + id;
  const baseline = 'a'.repeat(40);
  const scope = ['src/**'];
  const request = 'Keep keyboard focus on Help when the dialog closes.';
  const task = {
    id: 'ui/repair',
    description: 'Repair dialog focus.',
    when: 'The Help dialog closes.',
    instructions: 'Restore keyboard focus to the opener.',
    done: '- **Deliverable** A fix and evidence.\n- **Check** Escape returns focus to Help.',
    example:
      '- **Input** `src/help.ts` opens Help.\n- **Action** Press Escape.\n- **Result** Focus returns to **Help**.',
    skills: [],
    outputs: {
      result: {
        type: 'data',
        description: 'Focused control',
        schema: { type: 'object', required: ['focus'] },
      },
      fixes: { type: 'patch', description: 'Dialog changes', verify: ['scope', 'tests'] },
      findings: { type: 'annotations', description: 'Affected code' },
      report: {
        type: 'document',
        template: 'review',
        description: 'Remaining concerns',
        optional: true,
      },
    },
  };
  const output = { id: 21, name: 'trace', kind: 'data', object: 'b'.repeat(64), size: 28 };
  const trace = {
    task: 'ui/trace',
    alias: 'before',
    position: 1,
    attempts: [
      {
        id: 11,
        at: started_at + 100,
        verdict: 'passed',
        verification: { checks: [], omitted: {}, files_changed: 0 },
        outputs: [output],
      },
    ],
  };
  const group = {
    id: 'dialog-' + id,
    name: 'dialog',
    role: 'group',
    objective: 'Fix the dialog handler.',
    scope,
    context: 'project',
    status: 'active',
    agent: 'reader',
    worktree: '.stopslop/local/worktrees/dialog-' + id,
    tasks: [trace, { position: 2, task: task.id, alias: 'repair', attempts: [] }],
  };
  const other = {
    id: 'button-' + id,
    name: 'button',
    role: 'group',
    objective: 'Repair the opener.',
    scope,
    context: 'project',
    status: 'complete',
    agent: 'writer',
    snapshot: 'c'.repeat(40),
    tasks: [
      {
        position: 1,
        task: 'ui/opener',
        alias: 'opener',
        attempts: [
          {
            id: 10,
            at: started_at + 75,
            verdict: 'passed',
            verification: { checks: [], omitted: {}, files_changed: 1 },
            outputs: [
              {
                id: 20,
                name: 'edit',
                kind: 'patch',
                object: baseline + '..' + 'c'.repeat(40),
                size: 170,
              },
            ],
          },
        ],
      },
    ],
  };
  const coordinator = {
    id: 'decision-' + id,
    name: 'coordinator',
    role: 'coordinator',
    objective: 'Choose the better fix.',
    scope: [],
    context: 'report',
    status: 'waiting',
    tasks: [
      {
        position: 1,
        task: 'evaluate/consolidation',
        alias: 'evaluate/consolidation',
        attempts: [],
      },
    ],
  };
  const stage = {
    position: 1,
    name: 'repair',
    status: 'active',
    consolidation: 'compare',
    baseline,
    assignments: [group, other, coordinator],
  };
  const run = {
    id,
    name: 'dialogs',
    request,
    mode: 'full',
    status: 'active',
    baseline,
    started_at,
    stages: [stage],
  };
  const brief = {
    run: id,
    assignment: group.id,
    request,
    stage: stage.name,
    objective: group.objective,
    position: 2,
    task,
    skills: [],
    scope,
    worktree: group.worktree,
    inputs: { 'repair.dialog.before.trace': output },
    instruction: 'Leave changes in the assigned checkout.',
    conflicts: [],
  };
  return { run, stage, group, other, coordinator, brief };
}

export function summary({ id, name, request, mode, status, started_at, stages }) {
  const completed = stages.filter((s) => s.status === 'complete').length;
  return {
    id,
    name,
    request,
    mode,
    status,
    started_at,
    stage: (stages[completed] ?? stages.at(-1)).name,
    completed,
    total: stages.length,
  };
}

export function finishGroup({ run, group, coordinator }) {
  group.tasks[1].attempts.push({
    id: 13,
    at: run.started_at + 400,
    verdict: 'passed',
    verification: {
      omitted: { report: 'No remaining concerns.' },
      checks: [{ check: 'scope' }, { check: 'tests', program: 'node', exit: 0 }],
      files_changed: 1,
    },
    outputs: [
      { id: 22, name: 'result', kind: 'data', object: 'f'.repeat(64), size: 16 },
      {
        id: 23,
        name: 'fixes',
        kind: 'patch',
        object: run.baseline + '..' + 'd'.repeat(40),
        size: 140,
      },
      { id: 24, name: 'findings', kind: 'annotations', object: 'e'.repeat(64), size: 7 },
    ],
  });
  group.status = 'complete';
  group.snapshot = 'd'.repeat(40);
  group.worktree = null;
  coordinator.status = 'ready';
}

export function finishStage({ run, stage, coordinator, group }) {
  const snapshot = group.snapshot;
  Object.assign(coordinator, { status: 'complete', agent: 'lead', selected: group.name, snapshot });
  coordinator.tasks[0].attempts.push({
    id: 14,
    at: run.started_at + 500,
    verdict: 'passed',
    verification: { groups: ['dialog', 'button'], selected: group.name, checks: [] },
    outputs: [
      { id: 25, name: 'handoff', kind: 'data', object: '1'.repeat(64), size: 110 },
      { id: 26, name: 'reviews', kind: 'data', object: '2'.repeat(64), size: 84 },
      { id: 27, name: 'patch', kind: 'patch', object: run.baseline + '..' + snapshot, size: 140 },
    ],
  });
  Object.assign(stage, { status: 'complete', snapshot });
  run.status = 'review';
}
