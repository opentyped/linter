import assert from "node:assert/strict";
import { test } from "node:test";
import { runnerImport } from "vite";

const {
  module: { rejectedMark },
} = await runnerImport("./src/_components/studio/recovery.tsx", {
  resolve: { alias: { "@": process.cwd() + "/src" } },
});

const mark = { run: 7, position: 3, status: "done", note: "approved for step 3" };
const stale = {
  kind: "aborted",
  reason: "stale_position",
  message: "another editor finished this step",
  details: { metadata: { run: "7", expected: "4" } },
};

test("the rejected note stays on the old step and never carries an approval action", () => {
  for (const error of [
    stale,
    { ...stale, reason: "already_active" },
    { ...stale, reason: "run_complete", kind: "failed_precondition" },
  ]) {
    assert.deepEqual(rejectedMark(error, mark), {
      run: 7,
      position: 3,
      note: mark.note,
      message: stale.message,
    });
  }
});

test("only a typed conflict for the selected run should replace the form", () => {
  assert.equal(rejectedMark(stale, { ...mark, run: 8 }), undefined);
  assert.equal(rejectedMark({ ...stale, details: {} }, mark), undefined);
  assert.equal(rejectedMark({ ...stale, kind: "invalid_argument" }, mark), undefined);
  assert.equal(rejectedMark({ ...stale, reason: "stale_document" }, mark), undefined);
  assert.equal(rejectedMark(stale, { run: 7 }), undefined);
});
