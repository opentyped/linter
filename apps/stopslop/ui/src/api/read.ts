// The repository as the server tells it: its map, and what is wrong with it.

import type { File, Problem, Repo } from '@/api';

import { clusters } from './cluster';
import { getMap, getProblems, type Schema } from './http';

const NONE = 'no layer';

function unsigned(value: unknown): value is number {
  return typeof value === 'number' && Number.isSafeInteger(value) && value >= 0;
}

// openapi-fetch widens tuples to arrays. Check the positions against the generated type.
function dependency(row: unknown[]): Schema['Map']['ties'][number] {
  if (!Array.isArray(row) || row.length !== 4) throw new Error('Invalid dependency tuple');
  const [from, to, count, sure] = row;
  if (!unsigned(from) || !unsigned(to) || from === to)
    throw new Error('Invalid dependency endpoints');
  if (!unsigned(count) || count === 0 || count > 0xffffffff)
    throw new Error('Invalid dependency count');
  if (typeof sure !== 'boolean') throw new Error('Invalid dependency resolution');
  return [from, to, count, sure];
}

/** Each call starts its own map request. Aborting it leaves other signals alone. */
export async function load(signal: AbortSignal): Promise<Repo> {
  return repository(await getMap(signal));
}

export function repository(map: Awaited<ReturnType<typeof getMap>>): Repo {
  const { ties, files: told, layers, ...rest } = map;
  const files = told.map(({ places, ...file }): File => {
    const [first = { layer: NONE, instance: NONE }, ...inner] = places;
    const layer = places.at(-1)?.layer ?? NONE;
    return {
      ...file,
      layer,
      home: first.instance,
      places: [first, ...inner],
      uses: [],
      usedBy: [],
    };
  });
  for (const row of ties) {
    const [one, other, count, sure] = dependency(row);
    const from = files[one];
    const to = files[other];
    if (!from || !to) throw new Error('Invalid dependency file index');
    from.uses.push({ file: to, count, sure });
    to.usedBy.push({ file: from, count, sure });
  }
  const byPath = new Map(files.map((file) => [file.path, file]));
  return { ...rest, layers: [...layers, NONE], clusters: clusters(files), files, byPath };
}

function validRevision(value: unknown) {
  return value === undefined || (typeof value === 'string' && /^[0-9a-f]{64}$/.test(value));
}

function validDocument(value: unknown) {
  return value === undefined || (typeof value === 'string' && value.trim().length > 0);
}

function validFinding(finding: Problem | null) {
  return (
    finding !== null &&
    typeof finding.path === 'string' &&
    typeof finding.rule === 'string' &&
    typeof finding.message === 'string' &&
    typeof finding.firm === 'boolean' &&
    validRevision(finding.revision) &&
    validDocument(finding.document) &&
    (finding.hint === null || typeof finding.hint === 'string') &&
    (finding.line === null || unsigned(finding.line)) &&
    unsigned(finding.spec)
  );
}

function readReport(report: Pick<Schema['Report'], 'findings' | 'unasked'>) {
  const { findings, unasked } = report;
  if (!Array.isArray(findings) || !findings.every(validFinding))
    throw new Error('Invalid findings in check report');
  if (!Array.isArray(unasked) || !unasked.every((rule) => typeof rule === 'string'))
    throw new Error('Invalid skipped rules in check report');
  return { problems: findings, unasked };
}

/**
 * Each check makes a request. With `reuse`, the server may return a report less than a minute
 * old if the project inputs still match.
 * Pass false for a fresh report. Automatic checks skip rules that need permission to run programs.
 */
export async function check(signal: AbortSignal, reuse = true) {
  return readReport(await getProblems(signal, reuse));
}
