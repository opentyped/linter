import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { after, test } from 'node:test';
import { Window } from 'happy-dom';
import { act, createElement } from 'react';
import { createServer } from 'vite';

const window = new Window({ url: 'http://localhost/#/workflows/packages' });
const { document } = window;
Object.assign(globalThis, { window, document, IS_REACT_ACT_ENVIRONMENT: true });
for (const key of [
  'Node',
  'HTMLElement',
  'getComputedStyle',
  'requestAnimationFrame',
  'cancelAnimationFrame',
])
  globalThis[key] = window[key];
Object.defineProperty(globalThis, 'navigator', { value: window.navigator });
globalThis.Request = class extends Request {
  constructor(input, options) {
    super(typeof input === 'string' ? new URL(input, window.location.href) : input, options);
  }
};
let respond;
globalThis.fetch = (request) => respond(request);

// HappyDOM has no layout. React Flow keeps nodes hidden until it measures them.
for (const [key, size] of Object.entries({ offsetWidth: 274, offsetHeight: 240 })) {
  const { get } = Object.getOwnPropertyDescriptor(HTMLElement.prototype, key);
  Object.defineProperty(HTMLElement.prototype, key, {
    get() {
      return this.matches('.react-flow, .react-flow__renderer, .react-flow__node')
        ? size
        : get.call(this);
    },
  });
}
globalThis.ResizeObserver = class extends window.ResizeObserver {
  constructor(callback) {
    super(callback);
    this.callback = callback;
  }
  observe(target) {
    if (target.matches('.react-flow__node')) queueMicrotask(() => this.callback([{ target }]));
  }
};

const { createRoot } = await import('react-dom/client');
const vite = await createServer({
  configFile: false,
  server: { middlewareMode: true, hmr: false, ws: false, watch: null },
  resolve: { alias: { '@': process.cwd() + '/src' } },
});
after(async () => {
  await vite.close();
  await window.happyDOM.close();
});
const css = await vite.ssrLoadModule('@xyflow/react/dist/style.css?inline');
document.head.appendChild(document.createElement('style')).textContent = css.default;
const { Studio } = await vite.ssrLoadModule('/src/_components/studio/index.tsx');

// Both bundled skills store the complete Markdown in a literal body block.
const skills = new URL('../../../../domain/workflows/workflow/skills/', import.meta.url);
const lessons = ['structure/packages', 'process/review'].map((id) => {
  const body = readFileSync(new URL(id + '.yml', skills), 'utf8')
    .replace(/^body: \|\r?\n/, '')
    .replace(/^  /gm, '');
  return { id, body };
});
const review = {
  id: 'evaluate/generality',
  description: 'Find reusable behavior.',
  delegate: true,
  when: 'Reviewing a package.',
  goal: 'Trace actual callers.',
  done: '- **Deliverable** A caller map.\n- **Check** Every caller has a file and line.',
  example:
    '- **Input** `src/line.ts` exports read.\n- **Action** Trace reads from the editor.\n- **Result** Only `src/editor.ts:24` calls read.',
  skills: lessons.map((lesson) => lesson.id),
};
const design = {
  id: 'design/extraction',
  description: 'Plan extraction.',
  delegate: false,
  when: 'Candidates exist.',
  goal: 'Compare destinations.',
  done: 'Moves are justified.',
  skills: [],
};
const steps = [
  { name: 'scope', tasks: ['describe/scope'] },
  { name: 'review', tasks: [review.id, design.id, review.id] },
  { name: 'evidence', tasks: ['change/annotations'] },
];
const workflow = { id: 'packages', description: 'Review a directory.', steps };
const catalog = {
  workflows: [workflow],
  tasks: [
    review,
    design,
    { ...design, id: 'describe/scope' },
    { ...design, id: 'change/annotations' },
  ],
  skills: lessons.map(({ id }) => ({ id, body: 'Old catalog text' })),
};
const scope = 'Only change/ tasks may edit project files.';

function preview(tasks = [review, design, review]) {
  const assignments = tasks.map((task, i) => ({
    action: task.delegate ? 'Delegate to a fresh reader.' : 'Handle this assignment yourself.',
    item: {
      position: i + 2,
      stage: 'review',
      task,
      lessons: task.skills.length ? lessons : [],
      status: 'pending',
      operation: null,
      note: '',
    },
  }));
  return Response.json({ scope, assignments });
}

const find = (selector) => document.querySelector(selector);
const button = (name) =>
  [...document.querySelectorAll('button')].find(
    (b) => b.textContent === name || b.getAttribute('aria-label') === name,
  );
const click = (target) =>
  act(async () => (typeof target === 'string' ? button(target) : target).click());
const tasks = () => [...document.querySelectorAll('nav[aria-label="Stage tasks"] button')];
const selected = () => tasks().findIndex((b) => b.getAttribute('aria-pressed') === 'true');
const stage = 'View instructions for stage 2 review';
const post = (workflow, stage = 'review', mode = 'full') => [
  'POST',
  '/api/workflow-previews',
  { workflow, stage, mode },
];

function change(input, value, event = 'input') {
  return act(async () => {
    Object.getOwnPropertyDescriptor(Object.getPrototypeOf(input), 'value').set.call(input, value);
    input.dispatchEvent(new window.Event(event, { bubbles: true }));
  });
}

async function until(check) {
  for (let i = 0; i < 100 && !check(); i++)
    await act(async () => new Promise((resolve) => setTimeout(resolve, 10)));
  assert.ok(check(), document.body.textContent.slice(-350));
}

async function mount(t, ...responses) {
  const requests = [];
  respond = async (request) => {
    const path = new URL(request.url).pathname;
    if (path === '/api/catalog' && request.method === 'GET') return Response.json(catalog);
    requests.push([request.method, path, request.body && (await request.json())]);
    return responses.shift() ?? preview();
  };
  const root = createRoot(document.body);
  t.after(() => act(async () => root.unmount()));
  await act(async () => root.render(createElement(Studio, { views: ['workflow'] })));
  await until(() => button(stage)?.closest('.react-flow__node').style.visibility === 'visible');
  assert.deepEqual(requests, []);
  return requests;
}

test('stage opens the first assignment with rendered lessons and copies its exact Markdown', async (t) => {
  const requests = await mount(t);
  const input = document.querySelectorAll('textarea:not([aria-hidden])')[1];
  await change(input, 'Inspect src/io');
  await click(stage);
  await until(() => find('dialog ol li strong'));
  const dialog = find('dialog[open]');
  assert.equal(
    document.getElementById(dialog.getAttribute('aria-labelledby')).textContent,
    'Stage 2 · review',
  );
  assert.equal(selected(), 0);
  assert.equal(find('dialog h1').textContent, review.id);
  assert.deepEqual(
    [...dialog.querySelectorAll('h3')].map((h) => h.textContent),
    review.skills,
  );
  const firstRule = /^1\. \*\*(.+?)\*\*/m.exec(lessons[0].body)[1];
  assert.equal(find('dialog ol li strong').textContent, firstRule);
  assert.match(dialog.textContent, /Worked example/);
  assert.match(dialog.textContent, /Only src\/editor\.ts:24 calls read/);
  await click('Copy Markdown');
  assert.equal(find('dialog [role=status]').textContent, 'Copied');
  await click('Markdown');
  assert.equal(find('dialog h1'), null);
  const raw = find('dialog pre').textContent;
  assert.ok(raw.startsWith('# ' + review.id));
  assert.equal(await navigator.clipboard.readText(), raw);
  for (const text of [
    'Stage review · Task 2 · Delegate',
    review.description,
    'Inspect src/io',
    'Delegate to a fresh reader.',
    scope,
    review.when,
    review.goal,
    review.done,
    '## Worked example',
    review.example,
    ...lessons.map((lesson) => lesson.body),
  ])
    assert.ok(raw.includes(text), text);
  assert.ok(!raw.includes(design.goal) && !raw.includes('Old catalog text'));
  await click('Preview');
  assert.ok(find('dialog ol li strong'));
  await click(tasks()[1]);
  assert.equal(selected(), 1);
  assert.equal(find('dialog h1').textContent, design.id);
  assert.match(dialog.textContent, /Handle this assignment yourself/);
  assert.ok(dialog.textContent.includes(design.goal));
  assert.equal(find('dialog ol li strong'), null);
  assert.doesNotMatch(
    dialog.textContent,
    /Copied|Worked example|Only src\/editor\.ts:24 calls read/,
  );
  await click('Copy Markdown');
  assert.ok((await navigator.clipboard.readText()).includes(design.goal));
  assert.ok((await navigator.clipboard.readText()).includes('Stage review · Task 3 · Coordinator'));
  await click('Close instructions');
  assert.equal(find('dialog'), null);
  assert.equal(input.value, 'Inspect src/io');
  assert.ok(button('Save workflow').disabled);
  assert.deepEqual(requests, [post(workflow)]);
});

test('an approval step identifies the human decision in the UI and the copied instructions', async (t) => {
  const data = await preview([design]).json();
  data.assignments[0].item.operation = 'approval';
  data.assignments[0].item.task.id = 'design/approval';
  data.assignments[0].action = 'Stop. A person must approve in the UI or CLI.';
  await mount(t, Response.json(data));
  await click(stage);
  await until(() => find('dialog h1'));
  assert.match(find('dialog').textContent, /1 of 1 · Human approval/);
  await click('Copy Markdown');
  assert.match(await navigator.clipboard.readText(), /Stage review · Task 2 · Human approval/);
});

test('task rows open the selected occurrence and preserve the draft order without saving', async (t) => {
  const requests = await mount(t, preview(), preview(), preview([design, review, review]));
  for (const index of [1, 2]) {
    const id = steps[1].tasks[index];
    await click('View instructions for ' + id + ' (task ' + (index + 1) + ')');
    await until(() => find('dialog h1'));
    assert.equal(selected(), index);
    assert.ok(tasks()[index].textContent.includes('Task ' + (index + 2)));
    assert.ok(tasks()[index].textContent.includes(id));
    assert.equal(find('dialog h1').textContent, id);
    await click('Close instructions');
  }
  await click(find('[title="Move earlier: design/extraction"]'));
  assert.equal(find('dialog'), null);
  await click(stage);
  await until(() => find('dialog h1'));
  assert.equal(find('dialog h1').textContent, design.id);
  await click('Close instructions');
  assert.ok(!button('Save workflow').disabled);
  assert.ok(button('View instructions for design/extraction (task 1)'));
  const draft = {
    ...workflow,
    steps: steps.with(1, { name: 'review', tasks: [design.id, review.id, review.id] }),
  };
  assert.deepEqual(requests, [post(workflow), post(workflow), post(draft)]);
});

test('clipboard refusal keeps the selected Markdown available for manual copying', async (t) => {
  const requests = await mount(t);
  t.mock.method(navigator.clipboard, 'writeText', async () => {
    throw new Error('Denied');
  });
  await click('View instructions for evaluate/generality (task 1)');
  await until(() => find('dialog h1'));
  assert.equal(selected(), 0);
  await click('Copy Markdown');
  assert.match(find('dialog [role=status]').textContent, /Select the Markdown manually/);
  await click('Markdown');
  assert.ok(find('dialog pre').textContent.includes(review.goal));
  assert.deepEqual(requests, [post(workflow)]);
});

test('closing a loading stage prevents a late response from replacing the next preview', async (t) => {
  const pending = Promise.withResolvers();
  const requests = await mount(t, pending.promise);
  await click('View instructions for stage 3 evidence');
  await until(() => requests.length === 1);
  assert.match(find('dialog [role=status]').textContent, /Loading instructions/);
  await click('Close instructions');
  await click(stage);
  await until(() => find('dialog h1'));
  await act(async () => pending.resolve(preview([])));
  assert.equal(find('dialog h1').textContent, review.id);
  assert.deepEqual(requests, [post(workflow, 'evidence'), post(workflow)]);
});

test('retry keeps the chosen mode and distinguishes an excluded stage from an error', async (t) => {
  const failure = Response.json(
    { kind: 'failed_precondition', message: 'Missing task' },
    { status: 400 },
  );
  const requests = await mount(t, failure, preview([]));
  await change(find('input[aria-hidden=true]'), 'plan', 'change');
  await click('View instructions for stage 3 evidence');
  await until(() => button('Retry'));
  assert.match(find('dialog [role=alert]').textContent, /Missing task/);
  await click('Retry');
  await until(() =>
    find('dialog')?.textContent.includes('No tasks in this stage run in plan mode.'),
  );
  assert.equal(find('dialog [role=alert]'), null);
  assert.equal(button('Copy Markdown'), undefined);
  const expected = post(workflow, 'evidence', 'plan');
  assert.deepEqual(requests, [expected, expected]);
});
