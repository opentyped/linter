import assert from 'node:assert/strict';
import { test } from 'node:test';
import { runnerImport } from 'vite';

const {
  module: { fit, pick },
} = await runnerImport('./src/pages/layers/_components/map/view.ts', {
  resolve: { alias: { '@': process.cwd() + '/src' } },
});
const file = { path: 'a.rs' };
const cell = { x: 30, y: 40, w: 30, h: 10, file };
const child = { x: 20, y: 20, w: 50, h: 50, boxes: [], own: [file] };
const outer = { x: 0, y: 0, w: 100, h: 100, boxes: [child], own: [] };
const layout = { root: { boxes: [outer], own: [] }, cells: new Map([[file, cell]]) };

test('screen coordinates resolve to the innermost box and its file after zoom and pan', () => {
  const view = fit(outer, 500, 300).translate(-10, 8).scale(3);
  const at = (x, y) => pick(layout, view, view.apply([x, y]));
  assert.deepEqual(at(32, 45), { file, box: child });
  assert.deepEqual(at(28, 45), { file: null, box: child });
  assert.deepEqual(at(10, 45), { file: null, box: outer });
  assert.deepEqual(at(102, 45), { file: null, box: null });
});

test('fit centers the map and keeps a finite positive zoom in small or empty views', () => {
  for (const size of [0, 1, 30, 240, 500]) {
    const view = fit(outer, size, size);
    assert.ok(Number.isFinite(view.k) && view.k > 0 && view.k <= 2);
    assert.deepEqual(view.apply([50, 50]), [size / 2, size / 2]);
  }
  assert.ok(Number.isFinite(fit({ ...outer, w: 0, h: 0 }, 400, 600).k));
});

const {
  module: { repository },
} = await runnerImport('./src/api/read.ts');
const map = {
  name: 'example',
  files: ['caller.ts', 'callee.ts'].map((path) => ({
    path,
    lines: 1,
    places: [],
    test: false,
    cluster: null,
  })),
  layers: [],
};

test('dependency counts and resolution survive both directions', () => {
  const {
    files: [caller, callee],
  } = repository({
    ...map,
    ties: [
      [0, 1, 2, true],
      [0, 1, 1, false],
    ],
  });
  assert.deepEqual(
    caller.uses.map(({ file, count, sure }) => [file.path, count, sure]),
    [
      ['callee.ts', 2, true],
      ['callee.ts', 1, false],
    ],
  );
  assert.equal(callee.usedBy[0].file, caller);
  assert.equal(callee.usedBy[0].count, 2);
  assert.equal(callee.usedBy[1].sure, false);
  assert.deepEqual(callee.uses, []);
  assert.deepEqual(caller.usedBy, []);
});

const {
  module: { pulls },
} = await runnerImport('./src/api/pull.ts');

test('equal package totals keep the first package, even when it catches up last', () => {
  const files = ['home', 'first', 'second', 'first', 'tests', 'home'].map((instance, i) => ({
    ...map.files[0],
    path: instance + '/' + i,
    places: [{ layer: 'ui', instance }],
    test: i === 4,
    cluster: i >= 1 && i <= 3 ? 0 : null,
  }));
  const repo = repository({
    ...map,
    files,
    layers: ['ui'],
    ties: [
      [1, 0, 1, true],
      [2, 0, 3, true],
      [3, 0, 2, true],
      [4, 0, 9, true],
      [2, 0, 8, false],
      [5, 0, 2, false],
      [0, 1, 1, false],
      [0, 2, 3, false],
      [0, 3, 2, false],
    ],
  });
  assert.equal(repo.clusters[0], 'first');
  assert.deepEqual(pulls(repo), [{ file: repo.files[0], by: 'first', count: 3, own: 2 }]);
});

test('a malformed edge rejects the map instead of showing incomplete dependencies', () => {
  for (const row of [
    null,
    {},
    [0, 1, 1],
    [0, 1, 1, true, 2],
    [0, 1, false, 2],
    [0, 1, 1, 'false'],
    [0.5, 1, 1, true],
    ['0', 1, 1, true],
    [0, 1, 0, true],
    [0, 1, 1.5, true],
    [0, 1, 2 ** 32, true],
    [0, 0, 1, true],
    [-1, 1, 1, true],
    [0, 2, 1, true],
  ]) {
    assert.throws(() => repository({ ...map, ties: [[0, 1, 1, true], row] }), /Invalid dependency/);
  }
});

const options = { resolve: { alias: { '@': process.cwd() + '/src' } } };
const {
  module: { arrange, TITLE },
} = await runnerImport('./src/pages/layers/_components/map/layout.ts', options);
const {
  module: { draw },
} = await runnerImport('./src/pages/layers/_components/map/draw.ts', options);
const example = repository({
  ...map,
  layers: ['ui'],
  files: map.files.map((file) => ({
    ...file,
    lines: 100,
    places: [{ layer: 'ui', instance: 'app' }],
    cluster: 0,
  })),
  ties: [],
});

test('hiding the last layer leaves a centered, empty map in both groupings', () => {
  for (const grouping of ['package', 'cluster']) {
    assert.equal(arrange(example, grouping, new Set()).cells.size, 2);
    const { root, cells, boxes } = arrange(example, grouping, new Set(['ui']));
    assert.equal(cells.size, 0);
    assert.equal(boxes.length, 0);
    assert.ok(root.w >= 0 && root.h >= 0);
    const view = fit(root, 600, 400);
    assert.deepEqual(view.apply([root.w / 2, root.h / 2]), [300, 200]);
  }
});

test('long package chains keep cycles visible and hide only the shortcut', () => {
  const size = 8192;
  const files = Array.from({ length: size }, (_, i) => ({
    ...map.files[0],
    path: `p${i}/mod.ts`,
    places: [{ layer: 'ui', instance: `p${i}` }],
  }));
  const ties = Array.from({ length: size - 1 }, (_, i) => [i, i + 1, 1, true]);
  ties.push([size - 1, size - 2, 1, true], [0, size - 1, 1, true]);
  const repo = repository({ ...map, layers: ['ui'], files, ties });
  const result = arrange(repo, 'package', new Set());
  assert.equal(result.cells.size, size);
  assert.equal(result.flows.length, size + 1);
  assert.deepEqual(
    result.flows
      .filter((flow) => !result.plain.has(flow))
      .map(({ from, to }) => [from.key, to.key]),
    [['p0', `p${size - 1}`]],
  );
});

test('labels switch from overlays to file names when a title fits, after issue outlines', () => {
  const layout = arrange(example, 'package', new Set());
  const theme = {
    ink: [1, 2, 3],
    edge: [4, 5, 6],
    soft: [7, 8, 9],
    critical: [255, 0, 0],
    surface: [255, 255, 255],
    layers: new Map(),
  };
  const wrong = new Set(['caller.ts']);
  const paint = (scale) => {
    const events = [];
    const ctx = {
      getTransform: () => ({ a: scale, d: scale, e: 0, f: 0 }),
      canvas: { width: 500, height: 300 },
      save: () => events.push('save'),
      restore: () => events.push('restore'),
      scale() {},
      fillRect() {},
      strokeRect() {
        if (this.strokeStyle === 'rgba(255,0,0,1)') events.push('issue');
      },
      measureText: (text) => ({ width: text.length * 3 }),
      fillText: (text) => events.push(text),
    };
    draw(ctx, { layout, scale, theme, wrong, file: null, box: null });
    return events;
  };
  assert.deepEqual(paint(12 / TITLE), ['save', 'issue', 'app', 'restore']);
  assert.deepEqual(paint(13 / TITLE), ['save', 'issue', 'app', 'caller', 'callee', 'restore']);
  assert.deepEqual(paint(1), ['save', 'issue', 'app', 'caller.ts', 'callee.ts', 'restore']);
});
