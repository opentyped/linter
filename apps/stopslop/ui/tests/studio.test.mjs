import assert from 'node:assert/strict';
import { test } from 'node:test';
import { act } from 'react';
import {
  bindings,
  api,
  button,
  change,
  click,
  field,
  select,
  setup,
  studio,
  until,
} from './studio.mjs';

const renderComponent = await setup();
const { EditorView } = await import('@codemirror/view');
const vite = await studio();
const { Library } = await vite.ssrLoadModule('/src/_components/studio/library.tsx');
const { Editor } = await vite.ssrLoadModule('/src/_components/studio/editor.tsx');

const { Studio } = await vite.ssrLoadModule('/src/_components/studio/index.tsx');

const report = {
  type: 'data',
  description: 'Focus after Escape',
  schema: { type: 'object', required: ['focus'] },
};
const task = {
  id: 'ui/check',
  description: 'Check',
  skills: [],
  when: 'A dialog opens',
  instructions: 'Press Escape',
  done: '- **Deliverable** A keyboard test for Help.\n- **Check** Escape returns focus to Help.',
  example: '',
  outputs: { report },
};
const group = { name: 'keys', objective: 'Check keyboard access', tasks: [task.id] };
const stage = { name: 'review', groups: [group] };
const workflow = { id: 'dialogs', description: 'Review keyboard navigation', stages: [stage] };
const catalog = {
  bindings,
  skills: ['ui/write', 'other/write', 'ui/read'].map((id) => ({ id, body: 'Instructions' })),
  tasks: [task],
  workflows: [workflow],
  origins: {
    'task/ui/check': 'project',
    'workflow/dialogs': 'project',
    'skill/ui/write': 'builtin',
    'skill/ui/read': 'override',
    'skill/other/write': 'project',
  },
};

function mount(t, Component) {
  const render = renderComponent(t, Component);
  return (props) => render({ catalog, ...props });
}

const type = (value, input = document.querySelector('input')) => change(input, value);
const entries = () => [...document.querySelectorAll('button[aria-current]')];

const stub = '- **Input** \n- **Action** \n- **Result** ';
const source = (label) =>
  EditorView.findFromDOM(document.querySelector(`.cm-content[aria-label="${label}"]`));

async function exampleView() {
  const editor = () => document.querySelector('.cm-content[aria-label="Worked example"]');
  await until(editor);
  return EditorView.findFromDOM(editor());
}

function replace(view, insert) {
  return act(async () =>
    view.dispatch({ changes: { from: 0, to: view.state.doc.length, insert } }),
  );
}

test('a new task checks the full ID within its own kind and preserves the group on reset', async (t) => {
  const render = mount(t, Editor);
  const save = t.mock.fn();
  await render({ kind: 'task', group: 'ui', dirty: t.mock.fn(), save });
  const input = document.querySelector('input');
  assert.equal(input.value, 'ui/');
  await type('ui/Check');
  assert.match(document.body.textContent, /Enter a valid name/);
  assert.ok(button('Save task').disabled);
  await type('ui/check');
  assert.match(document.body.textContent, /Name already in use/);
  assert.ok(button('Save task').disabled);
  await type('ui/write');
  assert.ok(button('Save task').disabled);
  await type('Review keyboard navigation', document.querySelector('textarea'));
  const view = await exampleView();
  assert.equal(view.state.doc.toString(), stub);
  await replace(source('When'), task.when);
  await replace(source('Instructions'), task.instructions);
  await replace(source('Done when'), task.done);
  assert.match(document.body.textContent, /three worked example bullets/);
  assert.match(document.body.textContent, /Indent with 0–3 spaces \(no tabs\)/);
  assert.ok(button('Save task').disabled);
  const example =
    '  - **Input** `src/help.ts` opens **Help**.  \n \n   - **Action**  Press Escape.\n - **Result** Focus returns to Help.\n';
  await replace(view, example);
  assert.match(document.body.textContent, /Add an output/);
  assert.ok(button('Save task').disabled);
  await click('+ Add output');
  await type('report', field('Output name'));
  await type(report.description, field('Output description'));
  assert.match(document.body.textContent, /Markdown/);
  assert.doesNotMatch(document.body.textContent, /Inline JSON Schema/);
  await select('Type', 'data');
  const schema = field('Inline JSON Schema').closest('details');
  const toggle = schema.querySelector('summary');
  assert.equal(toggle.textContent, 'Validation schema');
  assert.equal(schema.open, false);
  schema.open = true;
  for (const invalid of ['{', '[]', '{}']) {
    await type(invalid, field('Inline JSON Schema'));
    assert.match(document.body.textContent, /nonempty JSON Schema object for report/);
    assert.ok(button('Save task').disabled);
  }
  assert.equal(schema.open, true);
  schema.open = false;
  assert.match(toggle.textContent, /Invalid/);
  assert.ok(button('Save task').disabled);
  schema.open = true;
  assert.equal(field('Inline JSON Schema').value, '{}');
  await type(JSON.stringify(report.schema), field('Inline JSON Schema'));
  schema.open = false;
  assert.equal(toggle.textContent, 'Validation schema');
  const checks = field('Additional checks');
  await act(async () => checks.focus());
  await change(checks, 'review');
  await until(() => document.querySelector('[role=option]'));
  const option = document.querySelector('[role=option]');
  assert.equal(option.textContent, 'review');
  await click(option);
  await click('+ Add output');
  await type('report', field('Output name', 1));
  assert.match(document.body.textContent, /unique output names/);
  assert.ok(button('Save task').disabled);
  await type('notes', field('Output name', 1));
  await type('Test notes', field('Output description', 1));
  await select('Type', 'document', 1);
  assert.match(document.body.textContent, /template ID for notes/);
  assert.ok(button('Save task').disabled);
  await type('review', field('Template ID'));
  await click(document.querySelectorAll('[aria-label="Task outputs"] input[type=checkbox]')[1]);
  assert.equal(button('Save task').disabled, false);
  const preview = document.querySelector('[aria-label="Worked example preview"]');
  assert.equal(preview.querySelectorAll('li').length, 3);
  assert.ok([...preview.querySelectorAll('strong')].some((node) => node.textContent === 'Help'));
  await act(async () => button('Save task').click());
  assert.deepEqual(save.mock.calls[0].arguments[0], {
    ...task,
    id: 'ui/write',
    description: 'Review keyboard navigation',
    example,
    outputs: {
      report: { ...report, verify: ['review'] },
      notes: { type: 'document', template: 'review', description: 'Test notes', optional: true },
    },
  });
  await click('Discard edits');
  const reset = await exampleView();
  assert.equal(reset.state.doc.toString(), stub);
  assert.equal(field('Group/name').value, 'ui/');
  assert.ok(!button('Remove output'));
  assert.ok(button('Save task').disabled);
});

test('a missing example stays empty until the user inserts the template', async (t) => {
  const render = mount(t, Editor);
  const save = t.mock.fn();
  const dirty = t.mock.fn();
  await render({ kind: 'task', original: task, dirty, save });
  const view = await exampleView();
  assert.equal(view.state.doc.toString(), '');
  assert.deepEqual(
    dirty.mock.calls.map((c) => c.arguments),
    [[false]],
  );
  assert.match(document.body.textContent, /needs a worked example/);
  await act(async () => button('Insert template').click());
  assert.equal(view.state.doc.toString(), stub);
  assert.ok(button('Save task').disabled);
  await click('Discard edits');
  const reset = await exampleView();
  assert.equal(reset.state.doc.toString(), '');
  assert.equal(save.mock.callCount(), 0);
});

test('worked examples treat NEL as whitespace and BOM as content', async (t) => {
  const render = mount(t, Editor);
  await render({ kind: 'task', original: task, dirty: t.mock.fn() });
  const view = await exampleView();
  const bullets =
    '- **Input** `src/help.ts` opens Help.\n- **Action** Press Escape.\n- **Result** ';

  await replace(view, bullets + 'Help closes.\n\u0085');
  assert.equal(button('Save task').disabled, false, 'a NEL-only line is blank');
  await replace(view, bullets + 'Help closes.\n\ufeff');
  assert.ok(button('Save task').disabled, 'a BOM-only line is an extra line');
  await replace(view, bullets + '\u0085');
  assert.ok(button('Save task').disabled, 'NEL leaves the result empty');
  await replace(view, bullets + '\ufeff');
  assert.equal(button('Save task').disabled, false, 'BOM counts as result text');
});

test('existing Markdown is preserved and malformed worked examples block saving', async (t) => {
  const render = mount(t, Editor);
  const save = t.mock.fn();
  const original = { ...task, example: 'Open **Help**.' };
  await render({ kind: 'task', original, dirty: t.mock.fn(), save });
  const view = await exampleView();
  assert.equal(view.state.doc.toString(), original.example);
  await type('Edited', document.querySelector('textarea'));
  assert.ok(button('Save task').disabled);
  const input = '- **Input** `src/help.ts` opens Help.';
  const action = '- **Action** Press Escape.';
  const result = '- **Result** Help closes.';
  for (const lines of [
    ['x'],
    [input.replace('src/help.ts', '../help.ts'), action, result],
    [input.replace('src/help.ts', '/help.ts'), action, result],
    [input, action],
    [input, action, '- **Result**   '],
    [action, input, result],
    [input, '- **action** Press Escape.', result],
    [input, '- **Action**Press Escape.', result],
    [input, '- **Action**\tPress Escape.', result],
    [input, action, result].map((line) => '    ' + line),
    [input, action, result].map((line) => '\t' + line),
    [input, action, result, 'Extra'],
  ]) {
    const example = lines.join('\n');
    await replace(view, example);
    assert.ok(button('Save task').disabled, example);
  }
  await replace(view, [input, action, result].join('\n'));
  assert.equal(button('Save task').disabled, false);
  await click('Discard edits');
  const reset = await exampleView();
  assert.equal(reset.state.doc.toString(), original.example);
  assert.equal(save.mock.callCount(), 0);
});

test('workflow name errors take precedence over missing descriptions and group objectives', async (t) => {
  const render = mount(t, Editor);
  await render({ kind: 'workflow', group: '', dirty: t.mock.fn() });
  await type('dialogs');
  assert.match(document.body.textContent, /Name already in use/);
  assert.doesNotMatch(document.body.textContent, /Add a workflow description/);
  await type('new-design');
  assert.match(document.body.textContent, /Add a workflow description/);
  await type('Review a form', field('Workflow description'));
  assert.match(document.body.textContent, /Add a group objective/);
  assert.ok(button('Save workflow').disabled);
});

test('existing workflows keep their ID and require nonempty stages with valid unique names', async (t) => {
  const render = mount(t, Editor);
  const withGroup = (patch) => [{ ...stage, groups: [{ ...group, ...patch }] }];
  const cases = [
    [[], 'Add a stage'],
    [[{ ...stage, groups: [] }], 'Add a group'],
    [[{ ...stage, name: 'Bad' }], 'Use lowercase letters, digits, - or _ in stage IDs'],
    [[stage, stage], 'Use unique stage names'],
    [[{ ...stage, groups: [group, group] }], 'Use unique group names'],
    [[{ ...stage, consolidation: 'compare' }], 'Compare needs two or more groups'],
    [withGroup({ tasks: [] }), 'Add a task'],
    [withGroup({ tasks: [task.id, task.id] }), 'Use distinct aliases'],
    [withGroup({ publish: ['ui/check.missing'] }), 'Choose distinct outputs'],
    [withGroup({ scope: ['../src/**'] }), 'Use project-relative globs'],
    [[stage, { ...stage, name: 'next_2-a' }], ''],
  ];
  for (const [key, [stages, issue]] of cases.entries()) {
    const original = { ...workflow, stages };
    await render({ key, original, kind: 'workflow', dirty: t.mock.fn() });
    if (issue) assert.ok(button('Save workflow').disabled);
    else assert.equal(button('Save workflow'), undefined);
    await type('Edited', document.querySelector('textarea'));
    assert.doesNotMatch(document.body.textContent, /Name already in use/);
    if (issue) assert.ok(document.body.textContent.includes(issue), issue);
    assert.equal(button('Save workflow').disabled, !!issue);
  }
});

test('workflow checks that need a checkout require project context even for Markdown', async (t) => {
  const render = mount(t, Editor);
  const text = { type: 'text', description: 'Explain the result' };
  const cases = [
    ['blind', text, ['architecture'], true],
    ['report', text, ['build'], true],
    ['blind', text, ['tests'], true],
    ['report', report, ['tests'], true],
    ['project', text, ['architecture', 'build', 'tests'], false],
    ['report', text, ['review'], false],
  ];
  for (const [key, [context, output, verify, blocked]] of cases.entries()) {
    const stages = [{ ...stage, groups: [{ ...group, context }] }];
    const tasks = [{ ...task, outputs: { report: { ...output, verify } } }];
    await render({
      key,
      original: { ...workflow, stages },
      kind: 'workflow',
      catalog: { ...catalog, tasks },
      dirty: t.mock.fn(),
    });
    await type('Edited', field('Workflow description'));
    assert.equal(button('Save workflow').disabled, blocked, context + ' · ' + verify.join(', '));
    if (blocked) assert.match(document.body.textContent, /ui\/check needs project context/);
  }
});

test('library search preserves order, distinguishes full IDs and shows skill headings', async (t) => {
  const render = mount(t, Library);
  const pick = t.mock.fn();
  const skills = catalog.skills.with(0, { id: 'ui/write', body: '# Edit a dialog\n\nUse Escape.' });
  await render({ view: 'skill', selected: 'other/write', pick, catalog: { ...catalog, skills } });
  assert.deepEqual(
    entries().map((b) => [b.firstChild.textContent, b.querySelector('small').textContent]),
    [
      ['write', 'Built-in'],
      ['read', 'Override'],
      ['write', 'Project'],
    ],
  );
  assert.equal(entries()[2].getAttribute('aria-current'), 'true');
  await act(async () => entries()[2].click());
  assert.equal(pick.mock.callCount(), 0);
  await type('  UI/  ');
  assert.deepEqual(
    entries().map((b) => b.getAttribute('aria-label')),
    ['ui/write', 'ui/read'],
  );
  assert.equal(document.querySelector('[aria-current=true]'), null);
  await type('dialog');
  assert.equal(entries().length, 1);
  assert.equal(entries()[0].querySelector('small').textContent, 'Edit a dialog');
  await act(async () => entries()[0].click());
  await act(async () => document.querySelector('[title="New skill in ui"]').click());
  await act(async () => button('+ New skill').click());
  assert.deepEqual(
    pick.mock.calls.map((call) => call.arguments),
    [['ui/write'], [undefined, 'ui'], []],
  );
});

const taggedSkills = [
  {
    id: 'ui/write',
    title: 'Edit a dialog',
    description: 'Change a field.',
    body: '# Editing\n\nUse a form.',
    tags: ['ui', 'testing'],
    preload: true,
  },
  { id: 'ui/read', body: '# Inspect controls', tags: ['ui'] },
  { id: 'other/write', body: '# UI rules', tags: ['architecture'] },
  { id: 'other/legacy', body: '# No tags' },
];

const options = () => [...document.querySelectorAll('[role=option]')];

async function filterByTag(tag, label = 'Filter by tag') {
  const input = field(label);
  await act(async () => input.focus());
  await change(input, tag);
  await until(() => options().some((option) => option.textContent === tag));
  await click(options().find((option) => option.textContent === tag));
}

test('a skill override can only select existing domains and preserves them on other edits', async (t) => {
  let current = taggedSkills[0];
  const path = '/api/catalog/skill/ui%2Fwrite';
  const calls = api(t, (url, body, method) => {
    if (url === '/api/catalog')
      return {
        ...catalog,
        skills: [current],
        origins: { 'skill/ui/write': current === taggedSkills[0] ? 'builtin' : 'override' },
      };
    if (url === path && method === 'PUT') {
      current = body;
      return current;
    }
  });
  await renderComponent(t, Studio)({ views: ['skill'] });
  await until(() => document.querySelector('.cm-content[aria-label="Skill instructions"]'));
  const tags = () => field('Skill tags');
  const chips = () => [...document.querySelectorAll('.MuiChip-label')].map((e) => e.textContent);
  assert.deepEqual(chips(), ['ui', 'testing']);
  await change(field('Skill title'), 'Edit forms');
  await click('Save override');
  await until(() => button('Save skill'));
  const edited = { ...taggedSkills[0], title: 'Edit forms' };
  assert.deepEqual(current, edited);

  await act(async () => tags().focus());
  await change(tags(), 'new-domain');
  assert.equal(options().length, 0);
  assert.ok(button('Save skill').disabled);
  await change(tags(), 'testing');
  assert.ok(!options().some((option) => option.textContent === 'testing'));
  await filterByTag('api', 'Skill tags');
  assert.deepEqual(chips(), ['ui', 'testing', 'api']);
  await click('Discard edits');
  assert.deepEqual(chips(), ['ui', 'testing']);
  assert.ok(button('Save skill').disabled);
  await filterByTag('database', 'Skill tags');
  await click('Save skill');
  await until(
    () => button('Save skill')?.disabled && entries()[0]?.textContent.includes('#database'),
  );
  assert.deepEqual(current, { ...edited, tags: ['ui', 'testing', 'database'] });
  const clearTags = () =>
    click(tags().closest('.MuiAutocomplete-root').querySelector('[title="Clear"]'));
  await clearTags();
  await click('Save skill');
  await until(
    () => button('Save skill')?.disabled && !entries()[0]?.textContent.includes('#database'),
  );
  assert.ok(!('tags' in current));
  await filterByTag('ui', 'Skill tags');
  await clearTags();
  assert.ok(button('Save skill').disabled);
  assert.equal(calls.filter(([method]) => method === 'PUT').length, 3);
});

test('the skill library combines an exact tag with local filtering and text ranking', async (t) => {
  const matches = ['ui/read', 'ui/write'].map((id) => ({ kind: 'skill', id, description: 'Hit' }));
  const calls = api(t, (url) => {
    if (url === '/api/tools/catalog_search')
      return { result: JSON.stringify({ ranking: 'text', matches }) };
  });
  const pick = t.mock.fn();
  await mount(t, Library)({ view: 'skill', catalog: { ...catalog, skills: taggedSkills }, pick });
  assert.match(entries()[0].textContent, /#ui #testing/);
  await filterByTag('ui');
  assert.equal(entries().length, 2);
  assert.match(entries()[0].textContent, /Edit a dialog.*Preload/);
  await change(field('Search skills'), 'dialog');
  assert.equal(entries().length, 1);
  await change(field('Search skills'), '  restore focus  ');
  assert.equal(entries().length, 0);
  assert.deepEqual(calls, []);
  await click('Search by intent');
  await until(() => entries().length === 2);
  assert.deepEqual(calls, [
    ['POST', '/api/tools/catalog_search', { kind: 'skill', query: 'restore focus', tag: 'ui' }],
  ]);
  assert.match(document.body.textContent, /2 matches · text ranking/);
  assert.match(entries()[0].textContent, /ui\/read.*#ui/);
  await click(entries()[0]);
  assert.deepEqual(pick.mock.calls[0].arguments, ['ui/read']);
  await change(field('Search skills'), '');
  assert.equal(entries().length, 2);
  await change(field('Filter by tag'), '');
  assert.equal(entries().length, 4);
});

test('the task picker keeps selected IDs and offers ranked skills beyond literal matches', async (t) => {
  const original = {
    ...task,
    skills: ['other/legacy', 'other/write'],
    example:
      '- **Input** `help.ts` opens Help.\n- **Action** Press Escape.\n- **Result** Help closes.',
  };
  const matches = ['ui/read', 'missing/id', 'other/write', 'ui/write'].map((id) => ({
    id,
    kind: 'skill',
    description: 'Hit',
  }));
  const calls = api(t, (url) => {
    if (url === '/api/tools/catalog_search')
      return { result: JSON.stringify({ ranking: 'hybrid', matches }) };
  });
  const save = t.mock.fn();
  const render = mount(t, Editor);
  await render({
    kind: 'task',
    original,
    catalog: { ...catalog, skills: taggedSkills },
    dirty: t.mock.fn(),
    save,
  });
  await exampleView();
  await filterByTag('ui');
  const input = field('Skills');
  await act(async () => input.focus());
  await until(() => options().length === 2);
  assert.match(options()[0].textContent, /Edit a dialog.*#ui #testing/);
  await change(input, 'field');
  assert.equal(options().length, 1);
  await click('Clear search');
  assert.equal(input.value, '');
  assert.ok(button('Save task').disabled);
  await change(input, '  restore focus  ');
  assert.equal(options().length, 0);
  assert.ok(button('Save task').disabled);
  await act(async () => input.blur());
  await click('Search skills by intent');
  await until(() => options().length === 2);
  assert.match(document.body.textContent, /2 matches · hybrid ranking/);
  assert.match(options()[0].textContent, /ui\/read.*#ui/);
  await click(options()[0]);
  assert.equal(input.value, '');
  assert.equal(field('Filter by tag').value, 'ui');
  await act(async () => input.blur());
  await act(async () => input.focus());
  await until(() => options().length === 1);
  assert.match(options()[0].textContent, /Edit a dialog/);
  await click(options()[0]);
  await click('Save task');
  assert.deepEqual(save.mock.calls[0].arguments[0], {
    ...original,
    skills: [...original.skills, 'ui/read', 'ui/write'],
  });
  assert.deepEqual(calls, [
    ['POST', '/api/tools/catalog_search', { kind: 'skill', query: 'restore focus', tag: 'ui' }],
  ]);
});

test('the task picker supports keyboard text ranking without tags and ignores late results', async (t) => {
  const pending = Promise.withResolvers();
  const calls = api(t, async (url, body) => {
    if (url !== '/api/tools/catalog_search') return;
    if (body.query === 'first') await pending.promise;
    const id = body.query === 'first' ? 'ui/write' : 'ui/read';
    const matches = [{ kind: 'skill', id, description: 'Hit' }];
    return { result: JSON.stringify({ ranking: 'text', matches }) };
  });
  const render = mount(t, Editor);
  await render({ kind: 'task', original: task, dirty: t.mock.fn() });
  await exampleView();
  const input = field('Skills');
  const key = (key) =>
    act(async () => {
      input.dispatchEvent(new window.KeyboardEvent('keydown', { key, bubbles: true }));
    });
  await act(async () => input.focus());
  await change(input, 'first');
  await key('Enter');
  await until(() => calls.length === 1);
  await change(input, 'second');
  await key('Enter');
  await until(() => options().length === 1);
  await act(async () => pending.resolve());
  assert.match(document.body.textContent, /1 match · text ranking/);
  assert.match(options()[0].textContent, /ui\/read/);
  await key('ArrowDown');
  await key('Enter');
  assert.equal(input.value, '');
  assert.ok(button('Discard edits'));
  assert.deepEqual(calls, [
    ['POST', '/api/tools/catalog_search', { kind: 'skill', query: 'first' }],
    ['POST', '/api/tools/catalog_search', { kind: 'skill', query: 'second' }],
  ]);
});

test('workflow searches match the description and project origin', async (t) => {
  const render = mount(t, Library);
  await render({ view: 'workflow' });
  assert.equal(entries()[0].firstChild.textContent, 'Dialogs');
  assert.equal(entries()[0].getAttribute('aria-label'), workflow.id);
  await type('keyboard');
  assert.equal(entries()[0].querySelector('small').textContent, workflow.description);
  await type(' PROJECT ');
  assert.equal(entries().length, 1);
  await type('built-in');
  assert.equal(entries().length, 0);
});

test('an empty library distinguishes an empty query from a search with no results', async (t) => {
  const render = mount(t, Library);
  await render({ view: 'task', catalog: { ...catalog, tasks: [] } });
  assert.equal(document.querySelector('p').textContent, 'No tasks yet');
  await type('   ');
  assert.equal(document.querySelector('p').textContent, 'No tasks yet');
  await type('missing');
  assert.equal(document.querySelector('p').textContent, 'No matches');
});

test('compare, save and reset a full task override through the catalog API', async (t) => {
  const builtin = {
    ...task,
    example:
      '- **Input** `src/help.ts` opens Help.\n- **Action** Press Escape.\n- **Result** Help closes.',
  };
  const path = '/api/catalog/task/ui%2Fcheck';
  let current = builtin;
  const calls = api(t, (url, body, method) => {
    const origin = current === builtin ? 'builtin' : 'override';
    if (url === '/api/catalog')
      return {
        ...catalog,
        tasks: [current],
        origins: { ...catalog.origins, 'task/ui/check': origin },
      };
    if (url !== path) return;
    if (method === 'GET') return { current, builtin, origin };
    if (method === 'PUT') {
      current = body;
      return current;
    }
    if (method === 'DELETE') {
      current = builtin;
      return {};
    }
  });
  const render = renderComponent(t, Studio);
  await render({ views: ['task'] });
  await exampleView();
  assert.ok(button('Save override').disabled);
  assert.ok(!button('Delete'));
  await type('Record restored focus', field('Output description'));
  await click('Compare with built-in');
  const dialog = () => document.querySelector('[role=dialog]');
  await until(() => dialog()?.querySelector('h3'));
  assert.equal(dialog().querySelector('h3').textContent, 'outputs › report › description');
  assert.match(dialog().textContent, /Unsaved draft/);
  assert.deepEqual(
    [...dialog().querySelectorAll('pre')].map((el) => el.textContent),
    [report.description, 'Record restored focus'],
  );
  await click('Close');
  await click('Save override');
  await until(() => button('Reset to built-in'));
  assert.ok(button('Save task').disabled);
  await click('Compare with built-in');
  await until(() => dialog()?.textContent.includes('Saved definition'));
  await click('Close');
  const confirm = t.mock.method(window, 'confirm', () => false);
  await click('Reset to built-in');
  assert.equal(field('Output description').value, 'Record restored focus');
  confirm.mock.mockImplementation(() => true);
  await click('Reset to built-in');
  await until(() => button('Save override'));
  assert.equal(field('Output description').value, report.description);
  assert.deepEqual(calls, [
    ['GET', '/api/catalog', null],
    ['GET', path, null],
    [
      'PUT',
      path,
      { ...builtin, outputs: { report: { ...report, description: 'Record restored focus' } } },
    ],
    ['GET', '/api/catalog', null],
    ['GET', path, null],
    ['DELETE', path, {}],
    ['GET', '/api/catalog', null],
  ]);
});
