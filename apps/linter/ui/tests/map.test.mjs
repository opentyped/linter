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
