import assert from 'node:assert/strict';
import { execFile } from 'node:child_process';
import { mkdir, mkdtemp, readFile, readdir, rm, stat, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { test } from 'node:test';
import { promisify } from 'node:util';

const run = promisify(execFile);
const generator = resolve('generate.mjs');
const valid = `process.stdout.write(require("node:fs").readFileSync(${JSON.stringify(resolve('openapi.json'))}))`;

async function fixture(t) {
  const cwd = await mkdtemp(join(tmpdir(), 'stopslop-contract-'));
  t.after(() => rm(cwd, { recursive: true, force: true }));
  await mkdir(join(cwd, 'src/api'), { recursive: true });
  const contract = join(cwd, 'openapi.json');
  const client = join(cwd, 'src/api/generated.ts');
  await writeFile(contract, 'original contract');
  await writeFile(client, 'original client');
  // Node runs the apps and openapi fixtures in place of Cargo and the built CLI.
  const artifact = {
    reason: 'compiler-artifact',
    target: { name: 'stopslop', kind: ['bin'] },
    executable: process.execPath,
  };
  await writeFile(join(cwd, 'apps'), `console.log(JSON.stringify(${JSON.stringify(artifact)}))`);
  async function refresh(script) {
    await writeFile(join(cwd, 'openapi'), script);
    await run(process.execPath, [generator, process.execPath], { cwd });
  }
  return { cwd, contract, client, refresh };
}

test('failed exports and invalid contracts leave both files untouched', async (t) => {
  const { contract, client, refresh } = await fixture(t);
  for (const script of [
    `${valid}; process.exitCode = 2`,
    'console.log("not JSON")',
    'console.log(JSON.stringify({components:{schemas:{Kind:{enum:["missing"]}}}}))',
  ]) {
    await assert.rejects(refresh(script));
    assert.equal(await readFile(contract, 'utf8'), 'original contract');
    assert.equal(await readFile(client, 'utf8'), 'original client');
  }
});

test('refresh exports exact bytes and skips unchanged files', async (t) => {
  const { cwd, contract, client, refresh } = await fixture(t);
  await refresh(valid);
  assert.deepEqual(await readFile(contract), await readFile('openapi.json'));
  assert.deepEqual(await readFile(client), await readFile('src/api/generated.ts'));
  const modified = async () =>
    Promise.all([contract, client].map(async (p) => (await stat(p, { bigint: true })).mtimeNs));
  const before = await modified();
  await refresh(valid);
  assert.deepEqual(await modified(), before);
  assert.deepEqual((await readdir(cwd)).sort(), ['apps', 'openapi', 'openapi.json', 'src']);
});
