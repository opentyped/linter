import assert from 'node:assert/strict';
import { test } from 'node:test';
import { runnerImport } from 'vite';

const {
  module: { typography },
} = await runnerImport('./src/theme.ts');

test("the interface and editor use their platform's VS Code defaults", () => {
  for (const [platform, ui, editor, inline, size] of [
    ['MacIntel', '-apple-system', 'Menlo', "'SF Mono'", 12],
    ['Win32', 'Segoe WPC', 'Consolas', 'Consolas', 14],
    ['Linux x86_64', 'system-ui', 'Droid Sans Mono', "'Ubuntu Mono'", 14],
  ]) {
    const fonts = typography(platform);
    assert.equal(fonts.ui.split(',')[0], ui);
    assert.equal(fonts.editor.split(',')[0], editor);
    assert.equal(fonts.inline.split(',')[0], inline);
    assert.equal(fonts.size, size);
    assert.ok(fonts.ui.endsWith('sans-serif'));
    assert.ok(fonts.editor.endsWith('monospace'));
  }
});
