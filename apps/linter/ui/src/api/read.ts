// The repository as the server tells it: its map, and what is wrong with it.

import type { File, Problem, Repo } from "@/api";
import { getMap, getProblems, type Schema } from "./http";
import { clusters } from "./cluster";

const NONE = "no layer";

function unsigned(value: unknown): value is number {
  return typeof value === "number" && Number.isSafeInteger(value) && value >= 0;
}

// openapi-fetch widens tuples to arrays. Check the positions against the generated type.
function dependency(row: unknown[]): Schema["Map"]["ties"][number] {
  if (!Array.isArray(row) || row.length !== 4) throw new Error("Invalid dependency tuple");
  const [from, to, count, sure] = row;
  if (!unsigned(from) || !unsigned(to) || from === to)
    throw new Error("Invalid dependency endpoints");
  if (!unsigned(count) || count === 0 || count > 0xffffffff)
    throw new Error("Invalid dependency count");
  if (typeof sure !== "boolean") throw new Error("Invalid dependency resolution");
  return [from, to, count, sure];
}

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
    if (!from || !to) throw new Error("Invalid dependency file index");
    from.uses.push({ file: to, count, sure });
    to.usedBy.push({ file: from, count, sure });
  }
  const byPath = new Map(files.map((file) => [file.path, file]));
  return { ...rest, layers: [...layers, NONE], clusters: clusters(files), files, byPath };
}

/** Automatic checks skip rules requiring permission to run programs. */
export async function check(
  signal: AbortSignal,
): Promise<{ problems: Problem[]; unasked: string[] }> {
  const { findings, known, unasked } = await getProblems(signal);
  const tell = (accepted: boolean) => (one: Schema["Finding"]) => ({ ...one, known: accepted });
  return { problems: [...findings.map(tell(false)), ...known.map(tell(true))], unasked };
}
