import assert from "node:assert/strict";
import { test } from "node:test";
import { runnerImport } from "vite";

const {
  module: { fit, pick },
} = await runnerImport("./src/pages/layers/_components/map/view.ts");
const file = { path: "a.rs" };
const cell = { x: 30, y: 40, w: 30, h: 10, file };
const child = { x: 20, y: 20, w: 50, h: 50, boxes: [], own: [file] };
const outer = { x: 0, y: 0, w: 100, h: 100, boxes: [child], own: [] };
const layout = { root: { boxes: [outer], own: [] }, cells: new Map([[file, cell]]) };

test("screen coordinates resolve to the innermost box and its file after zoom and pan", () => {
  const view = fit(outer, 500, 300).translate(-10, 8).scale(3);
  const at = (x, y) => pick(layout, view, view.apply([x, y]));
  assert.deepEqual(at(32, 45), { file, box: child });
  assert.deepEqual(at(28, 45), { file: null, box: child });
  assert.deepEqual(at(10, 45), { file: null, box: outer });
  assert.deepEqual(at(102, 45), { file: null, box: null });
});

test("fit centers the map and keeps a finite positive zoom in small or empty views", () => {
  for (const size of [0, 1, 30, 240, 500]) {
    const view = fit(outer, size, size);
    assert.ok(Number.isFinite(view.k) && view.k > 0 && view.k <= 2);
    assert.deepEqual(view.apply([50, 50]), [size / 2, size / 2]);
  }
  assert.ok(Number.isFinite(fit({ ...outer, w: 0, h: 0 }, 400, 600).k));
});

const {
  module: { repository },
} = await runnerImport("./src/api/read.ts");
const map = {
  name: "example",
  files: ["caller.ts", "callee.ts"].map((path) => ({
    path,
    lines: 1,
    places: [],
    test: false,
    cluster: null,
  })),
  layers: [],
};

test("dependency counts and resolution survive both directions", () => {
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
      ["callee.ts", 2, true],
      ["callee.ts", 1, false],
    ],
  );
  assert.equal(callee.usedBy[0].file, caller);
  assert.equal(callee.usedBy[0].count, 2);
  assert.equal(callee.usedBy[1].sure, false);
  assert.deepEqual(callee.uses, []);
  assert.deepEqual(caller.usedBy, []);
});

test("a malformed edge rejects the map instead of showing incomplete dependencies", () => {
  for (const row of [
    null,
    {},
    [0, 1, 1],
    [0, 1, 1, true, 2],
    [0, 1, false, 2],
    [0, 1, 1, "false"],
    [0.5, 1, 1, true],
    ["0", 1, 1, true],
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
