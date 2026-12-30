import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { runnerImport } from 'vite';

const {
  module: { SetupPanel },
} = await runnerImport('./src/_components/report.tsx');

function panel(action, run) {
  const commands = ['stopslop init'];
  const setup =
    action === 'resume' || action === 'start' ? { action, run } : { action: 'terminal', commands };
  return renderToStaticMarkup(createElement(SetupPanel, { setup }));
}

test('setup shows only the terminal commands still needed', () => {
  assert.match(panel('init'), /stopslop init/);
  assert.doesNotMatch(panel('init'), /seed|href=/);
});

test('setup links to both project types or the exact pending run', () => {
  assert.match(panel('start'), /href="#\/workflows\/start_new"/);
  assert.match(panel('start'), /href="#\/workflows\/start_existing"/);
  const resume = panel('resume', 14);
  assert.match(resume, /href="#\/workflows\/runs\/14"/);
  assert.doesNotMatch(resume, /start_existing|start_new|stopslop seed/);
});
