import assert from "node:assert/strict";
import { test } from "node:test";
import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { runnerImport } from "vite";

const {
  module: { Status },
} = await runnerImport("./src/_components/studio/runs.tsx", {
  resolve: { alias: { "@": process.cwd() + "/src" } },
});

function buttons(operation, marks) {
  const task = { id: "design/step", skills: [] };
  const item = { task, lessons: [], operation, position: 1, status: "pending" };
  const run = { id: 1, items: [item], marks };
  const html = renderToStaticMarkup(createElement(Status, { run }));
  return [...html.matchAll(/>([^<>]+)<\/button>/g)].map((match) => match[1]);
}

test("the run form only shows ordinary marks offered by the server", () => {
  assert.deepEqual(buttons(null, ["blocked"]), ["Block"]);
  assert.deepEqual(buttons("interview", ["done", "active"]), ["Done", "Mark active"]);
});

test("a custom approval gets an explicit action without Done or Skip", () => {
  assert.deepEqual(buttons("approval", ["blocked", "active"]), [
    "Approve task",
    "Block",
    "Mark active",
  ]);
});
