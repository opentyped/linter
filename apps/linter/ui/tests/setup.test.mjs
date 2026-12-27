import assert from "node:assert/strict";
import { test } from "node:test";
import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { runnerImport } from "vite";

const {
  module: { SetupPanel },
} = await runnerImport("./src/_components/report.tsx");

function panel(action, run) {
  const commands = action === "init" ? ["linter init", "linter seed"] : ["linter seed"];
  const setup =
    action === "resume" || action === "start"
      ? { action, run }
      : { action: "terminal", commands, overwrite: action === "restore" };
  return renderToStaticMarkup(createElement(SetupPanel, { setup }));
}

test("setup shows only the terminal commands still needed", () => {
  assert.match(panel("init"), /linter init\nlinter seed/);
  assert.doesNotMatch(panel("seed"), /linter init/);
  assert.match(panel("seed"), /linter seed/);
  assert.match(panel("restore"), /overwrites bundled skills and tasks/);
  for (const step of ["init", "seed", "restore"]) {
    assert.doesNotMatch(panel(step), /href=/);
  }
});

test("setup links to both project types or the exact pending run", () => {
  assert.match(panel("start"), /href="#\/workflows\/start_new"/);
  assert.match(panel("start"), /href="#\/workflows\/start_existing"/);
  const resume = panel("resume", 14);
  assert.match(resume, /href="#\/workflows\/run:14"/);
  assert.doesNotMatch(resume, /start_existing|start_new|linter seed/);
});
