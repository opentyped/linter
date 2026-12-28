import assert from 'node:assert/strict';
import { test } from 'node:test';
import { runnerImport } from 'vite';

const base = {
  id: 'api/auth',
  body: 'old',
  revision: '1',
  template: 'note',
  files: ['a.rs'],
  folders: [],
  location: '.',
};
const draft = { ...base, body: 'local changes' };
const latest = { ...base, body: 'remote changes', revision: '2' };
const conflict = {
  kind: 'aborted',
  message: 'changed',
  reason: 'stale_revision',
  details: { metadata: { id: base.id } },
};

async function editor(t, ...responses) {
  const requests = [];
  const original = globalThis.Request;
  globalThis.Request = class extends original {
    constructor(input, options) {
      super(typeof input === 'string' ? new URL(input, 'http://localhost') : input, options);
    }
  };
  t.after(() => {
    globalThis.Request = original;
  });
  t.mock.method(globalThis, 'fetch', async (request) => {
    requests.push([
      request.method,
      new URL(request.url).pathname,
      request.body ? await request.json() : null,
    ]);
    const [status, body] = responses.shift();
    return Response.json(body, { status });
  });
  const { module } = await runnerImport('./src/pages/docs/model.ts', {
    resolve: { alias: { '@': process.cwd() + '/src' } },
  });
  return { ...module, requests };
}

test('file links preserve leading spaces and reject trailing spaces and databases', async (t) => {
  const { validPath } = await editor(t);
  assert.ok(validPath(' leading.rs'));
  for (const path of [
    'file.rs ',
    'dir /file.rs',
    'stopslop/stopslop.db',
    'data.sqlite',
    'data.sqlite3',
  ])
    assert.equal(validPath(path), false, path);
  assert.ok(validPath('stopslop/stopslop.db_helpers.py'));
});

test('folder links preserve root and nested paths and can be cleared', async (t) => {
  const { save, requests, problem, dirty } = await editor(t, [200, base], [200, base], [200, base]);
  const template = {
    id: 'design',
    folder_allowed: true,
    sections: [],
    min_files: 0,
    max_files: 10,
    max_chars: 100,
  };
  const catalog = { documents: [], folders: ['.', 'src/auth'] };
  const linked = { ...base, template: template.id, folders: ['src/auth'] };
  for (const folder of ['.', 'src/auth', null]) {
    const session = {
      base: linked,
      draft: { ...linked, body: 'updated', folders: folder ? [folder] : [] },
    };
    assert.equal(problem(session, template, catalog), undefined);
    await save(session);
  }
  assert.deepEqual(
    requests.map(([, , body]) => body.folders),
    [['.'], ['src/auth'], []],
  );
  assert.ok(dirty({ base: linked, draft: { ...linked, folders: [], location: '.' } }));
  assert.match(
    problem({ draft: linked }, template, { ...catalog, folders: ['.'] }),
    /missing folder/,
  );
  assert.ok(problem({ draft: linked }, { ...template, folder_allowed: false }, catalog));
});

test('a stale folder link refreshes available folders without changing the draft', async (t) => {
  const linked = { ...base, template: 'design', folders: ['old'] };
  const local = { ...linked, body: draft.body };
  const incoming = { ...linked, body: latest.body, revision: latest.revision };
  const catalog = { documents: [], folders: ['new'] };
  const { save, requests } = await editor(t, [409, conflict], [200, incoming], [200, catalog]);
  const session = { base: linked, draft: local };
  const before = structuredClone(session);
  assert.deepEqual(await save(session), { ...before, incoming, folders: ['new'] });
  assert.deepEqual(session, before);
  assert.deepEqual(requests.slice(1), [
    ['GET', '/api/docs/api%2Fauth', null],
    ['GET', '/api/docs', null],
  ]);
});

test('a concurrent edit loads only the matching document and keeps both versions', async (t) => {
  const { save, requests } = await editor(t, [409, conflict], [200, latest]);
  const session = await save({ base, draft });
  assert.deepEqual(session, { base, draft, incoming: latest });
  assert.equal(requests.length, 2);
  assert.equal(requests[0][2].revision, base.revision);
  assert.deepEqual(requests[0].slice(0, 2), ['PUT', '/api/docs/api%2Fauth']);
  assert.deepEqual(requests[1], ['GET', '/api/docs/api%2Fauth', null]);
});

test('only an explicit second save uses the reviewed revision', async (t) => {
  const saved = { ...draft, revision: '3' };
  const { save, requests } = await editor(t, [200, saved]);
  assert.deepEqual(await save({ base: latest, draft }), {
    base: saved,
    draft: saved,
    incoming: undefined,
  });
  assert.equal(requests.length, 1);
  assert.equal(requests[0][2].revision, latest.revision);
});

test('ambiguous, unrelated and duplicate failures never trigger an automatic read', async (t) => {
  const duplicate = { kind: 'already_exists', message: 'duplicate' };
  const { save, requests } = await editor(
    t,
    [409, {}],
    [409, { ...conflict, details: {} }],
    [409, duplicate],
  );
  await assert.rejects(save({ base, draft }), { kind: 'unknown' });
  await assert.rejects(save({ base, draft }), { kind: 'aborted' });
  await assert.rejects(save({ draft }), { kind: 'already_exists' });
  assert.equal(requests.length, 3);
});

test('a failed comparison never retries the write or replaces the draft', async (t) => {
  const failure = { kind: 'unavailable', message: 'busy' };
  const { save, requests } = await editor(t, [409, conflict], [503, failure]);
  const session = { base, draft };
  const before = structuredClone(session);
  await assert.rejects(save(session), { kind: 'unavailable' });
  assert.deepEqual(session, before);
  assert.deepEqual(
    requests.map(([method]) => method),
    ['PUT', 'GET'],
  );
});

test('a conflict for another ID cannot redirect the read', async (t) => {
  const other = { ...conflict, details: { metadata: { id: 'another' } } };
  const { save, requests } = await editor(t, [409, other]);
  await assert.rejects(save({ base, draft }), { kind: 'aborted' });
  assert.equal(requests.length, 1);
});

test('field errors explain a rejected save without replacing the draft', async (t) => {
  const details = {
    fields: [
      { field: 'files[1]', message: 'missing file' },
      { field: 'files[1]', message: 'missing file' },
      { field: 'folder', message: 'unknown folder' },
    ],
    metadata: { key: 'internal context' },
  };
  const failure = { kind: 'invalid_argument', message: 'Check associations', details };
  const { save, requests } = await editor(t, [400, failure]);
  const session = structuredClone({ base, draft });
  await assert.rejects(save(session), (error) => {
    assert.equal(error.name, 'ApiError');
    assert.equal(
      String(error),
      'Check associations · files[1]: missing file · folder: unknown folder',
    );
    assert.equal(error.message, failure.message);
    assert.deepEqual(error.details, details);
    return true;
  });
  assert.deepEqual(session, { base, draft });
  assert.equal(requests.length, 1);
});

test('a vanished folder refreshes choices without writing the new draft twice', async (t) => {
  const session = { draft: { ...draft, template: 'process', folders: ['src/old'] } };
  const before = structuredClone(session);
  const failure = {
    kind: 'not_found',
    message: 'folder not found',
    reason: 'missing_folder',
    details: { metadata: { path: session.draft.folders[0] } },
  };
  const catalog = { documents: [], folders: ['src/next'] };
  const { save, requests } = await editor(t, [404, failure], [200, catalog]);
  const result = await save(session);
  assert.equal(result.error.reason, 'missing_folder');
  assert.deepEqual(result.folders, catalog.folders);
  assert.deepEqual(session, before);
  assert.deepEqual(
    requests.map(([method]) => method),
    ['PUT', 'GET'],
  );
});

test('the editor follows the shared process document examples', async () => {
  const { readFile } = await import('node:fs/promises');
  const cases = JSON.parse(await readFile(new URL('./sections.json', import.meta.url), 'utf8'));
  const {
    module: { problem },
  } = await runnerImport('./src/pages/docs/model.ts', {
    resolve: { alias: { '@': process.cwd() + '/src' } },
  });
  const template = {
    id: 'process',
    sections: ['Steps', 'Checks'],
    min_files: 0,
    max_files: 100,
    max_chars: 100000,
  };
  const failures = [];
  for (const [id, valid, body] of cases) {
    const draft = { id, body, template: template.id, files: [], folders: [], location: '.' };
    const issue = problem({ draft }, template, { documents: [], folders: [] });
    if (!issue !== valid) failures.push([id, issue]);
  }
  assert.deepEqual(failures, []);
});

test('only the entities shape requires one contiguous table with earlier parts', async (t) => {
  const { problem, start } = await editor(t);
  const header =
    '# Source files\n## Entities\n| Entity | Definition | Parts |\n| --- | --- | --- |';
  const leaf = '| `File` | One source file. | — |';
  const collection = '| `Files` | A [collection](src/files.rs). | `File` |';
  const table = [header, leaf, collection, '| `Pair` | Both. | `File`, `Files` |'].join('\n');
  const template = {
    id: 'types',
    sections: [],
    starter: header + '\n| | | |',
    min_files: 0,
    max_files: 5,
    max_chars: 10000,
  };
  const { draft } = start(template);
  const check = (body, type = { ...template, shape: 'entities' }) =>
    problem({ draft: { ...draft, id: 'files', body } }, type, { documents: [] });
  assert.equal(check(table), undefined);
  const padded = '\n' + table.replace('## Entities', '\n## Entities\n') + '\n \n';
  assert.equal(check(padded.replaceAll('\n', '\r\n')), undefined);
  assert.equal(check(table.replace('## Entities', '   ## Entities')), undefined);
  for (const name of ['module::File', '行', '7', '_', '$']) {
    assert.equal(check(table.replaceAll('Files', name)), undefined);
  }
  for (const name of ['a,b', 'a|b', 'a\\b', 'a\u0085b', 'a`b', '::', '—', '📄']) {
    assert.match(check(table.replaceAll('Files', name)), /Line 6/, name);
  }
  assert.equal(check('An essay.', { ...template, shape: 'sections' }), undefined);
  assert.equal(check('An essay.', template), undefined);
  for (const [body, message] of [
    [draft.body, /Line 5.*name/],
    [table.replace('# Source files', '# '), /title/],
    [table.replace('## Entities', '# More\n## Entities'), /## Entities/],
    [table.replace('## Entities', 'Notes\n## Entities'), /## Entities/],
    [table.replace('## Entities', '## Types'), /## Entities/],
    [table.replace('## Entities', '    ## Entities'), /## Entities/],
    [table.replace('## Entities', '\t## Entities'), /## Entities/],
    [table.replace('Entity | Definition', 'Name | Details'), /Entity.*Definition.*Parts/],
    [table.replace('| ---', '\n| ---'), /header/],
    [table.replace('| ---', '| :---'), /header/],
    [header, /at least one/],
    [table.replace(collection, '\n' + collection), /Line 6.*blank/],
    [table + '\n## Notes', /table rows/],
    [table + '\nMore text', /table rows/],
  ]) {
    assert.match(check(body), message, body);
  }
  for (const [row, message] of [
    [leaf.slice(1), /outer pipes/],
    [leaf.slice(0, -1), /outer pipes/],
    ['| `File` | File. |', /three cells/],
    ['| `File` | File. | — | Extra |', /three cells/],
    ['| `File` | A \\| B | — |', /three cells/],
    ['| `File` | A \\| — |', /three cells/],
    ['| File | File. | — |', /backticked/],
    ['| `Two\u2003words` | File. | — |', /spaces/],
    ['| `File` suffix | File. | — |', /backticked/],
    [leaf, /unique/],
    ['| `Files` | \t\u0085 | — |', /definition/],
    [collection.replace('`File`', ''), /leaf/],
    [collection.replace('`File`', 'File'), /backticked/],
    [collection.replace('`File`', '`Files`'), /own part/],
    [collection.replace('`File`', '`Missing`'), /earlier/],
    [collection.replace('`File`', '`File`, `File`'), /only once/],
  ]) {
    assert.match(check([header, leaf, row].join('\n')), message, row);
  }
  assert.match(check([header, collection, leaf].join('\n')), /Line 5.*earlier/);
});

test('review requires a text change beyond Unicode whitespace, even before punctuation', async (t) => {
  const { problem } = await editor(t);
  const template = { id: 'note', sections: [], min_files: 1, max_files: 2, max_chars: 100 };
  const saved = { ...base, body: 'Two words.', stale: true, changed: ['a.rs'] };
  const check = (original, body, files = original.files) =>
    problem({ base: original, draft: { ...original, body, files } }, template, { documents: [] });
  for (const text of ['Two words .', 'Twowords.', 'Two\u0085words\u3000.\u202f', 'T w o\twords.']) {
    assert.match(check(saved, text), /file changes/);
    assert.match(check({ ...saved, stale: false }, text, ['b.rs']), /file changes/);
  }
  assert.equal(check(saved, 'Two words!'), undefined);
  const legacy = { ...saved, changed: [], template_violation: 'Remove the extra indent.' };
  assert.equal(check(legacy, 'Two words .'), undefined);
  assert.equal(check({ ...legacy, changed: ['a.rs'] }, 'Two words .'), legacy.template_violation);
});

test('each document category has an independent disclosure, including a single matching title', async () => {
  const { createElement } = await import('react');
  const { renderToStaticMarkup } = await import('react-dom/server');
  const {
    module: { Library },
  } = await runnerImport('./src/pages/docs/_components/library.tsx', {
    resolve: { alias: { '@': process.cwd() + '/src' } },
  });
  const documents = [
    { id: 'goal', title: 'Goal', template: 'goal' },
    { id: 'one', title: 'First', template: 'note' },
    { id: 'two', title: 'Second', template: 'note' },
  ];
  for (const readOnly of [false, true]) {
    const html = renderToStaticMarkup(
      createElement(Library, { documents, templates: [], selected: 'goal', readOnly }),
    );
    const groups = [...html.matchAll(/<details open="">(.*?)<\/details>/gs)].map(
      (match) => match[1],
    );
    assert.equal(groups.length, 2);
    assert.match(groups[0], /<summary[^>]*>goal <span>1<\/span><\/summary>.*aria-current="true"/s);
    assert.match(groups[1], /<summary[^>]*>note <span>2<\/span><\/summary>.*First.*Second/s);
  }
});

test('a document can move without tracking the destination or rewriting the text', async (t) => {
  const { save, requests, problem, dirty } = await editor(t, [200, base]);
  const moved = { base, draft: { ...base, location: 'src' } };
  const template = { id: 'note', sections: [], min_files: 1, max_files: 1, max_chars: 100 };
  const catalog = { documents: [], folders: ['.', 'src'] };
  assert.ok(dirty(moved));
  assert.equal(problem(moved, template, catalog), undefined);
  assert.ok(problem(moved, template, { ...catalog, folders: [] }));
  await save(moved);
  assert.equal(requests[0][2].location, 'src');
  assert.deepEqual(requests[0][2].folders, []);
});
