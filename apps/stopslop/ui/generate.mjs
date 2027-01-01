import { execFileSync } from 'node:child_process';
import { mkdtemp, readFile, rename, rm, writeFile } from 'node:fs/promises';
import openapiTS, { astToString, COMMENT_HEADER } from 'openapi-typescript';

// Normal UI builds use the checked-in contract and need no Rust installation.
const cargo = process.argv[2];
const cli = cargo && build(cargo);
const source = cli
  ? execFileSync(cli, ['openapi'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] })
  : await readFile('openapi.json', 'utf8');
const contract = JSON.parse(source);
const statuses = contract['x-error-statuses'];
const kinds = contract.components.schemas.Kind.enum;
if (
  !statuses ||
  Object.keys(statuses).length !== kinds.length ||
  !kinds.every((kind) => Number.isInteger(statuses[kind]))
) {
  throw new Error('Regenerate openapi.json with an HTTP status for every error kind');
}

const types = astToString(await openapiTS(contract));
const table = JSON.stringify(statuses, null, 2);
const domains = contract.components.schemas.Skill.properties.tags.items.enum;
if (!domains?.length) throw new Error('Regenerate openapi.json with the skill domains');
await publish(
  'src/api/generated.ts',
  `${COMMENT_HEADER}${types}
export const errorStatuses = ${table} as const satisfies Record<components["schemas"]["Kind"], number>;
export const skillDomains = ${JSON.stringify(domains, null, 2)} as const satisfies NonNullable<components["schemas"]["Skill"]["tags"]>;
`,
);

if (cli) await publish('openapi.json', source);

// Use Cargo's reported executable even when the checkout overrides target-dir.
function build(cargo) {
  const output = execFileSync(cargo, ['apps', '--message-format=json-render-diagnostics'], {
    encoding: 'utf8',
    stdio: ['ignore', 'pipe', 'inherit'],
    maxBuffer: 16 * 1024 * 1024,
  });
  for (const line of output.trim().split('\n')) {
    const { reason, target, executable } = JSON.parse(line);
    if (
      reason === 'compiler-artifact' &&
      target.name === 'stopslop' &&
      target.kind.includes('bin') &&
      executable
    ) {
      return executable;
    }
  }
  throw new Error('Cargo did not report a Stopslop executable');
}

async function publish(path, text) {
  try {
    if ((await readFile(path, 'utf8')) === text) return;
  } catch (error) {
    if (error.code !== 'ENOENT') throw error;
  }
  const directory = await mkdtemp(`${path}.`);
  try {
    const draft = `${directory}/draft`;
    await writeFile(draft, text);
    await rename(draft, path);
  } finally {
    await rm(directory, { recursive: true, force: true });
  }
}
