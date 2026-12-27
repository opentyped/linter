// The repository as the server tells it: its map, and what is wrong with it.

import type { File, Problem, Repo } from "@/api";
import { getMap, getProblems, type Schema } from "./http";
import { clusters } from "./cluster";

const NONE = "no layer";

/** The repository as it is now; an error is what is wrong with its spec. */
export async function load(): Promise<Repo> {
  const { ties, files: told, layers, ...rest } = await getMap();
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
  for (const [one, other, count, sure] of ties) {
    const [from, to] = [files[one], files[other]];
    if (!from || !to) continue;
    from.uses.push({ file: to, count, sure });
    to.usedBy.push({ file: from, count, sure });
  }
  const byPath = new Map(files.map((file) => [file.path, file]));
  return { ...rest, layers: [...layers, NONE], clusters: clusters(files), files, byPath };
}

/** Automatic checks skip rules requiring permission to run programs. */
export async function check(): Promise<{ problems: Problem[]; unasked: string[] }> {
  const { findings, known, unasked } = await getProblems();
  const tell = (accepted: boolean) => (one: Schema["Finding"]) => ({ ...one, known: accepted });
  return { problems: [...findings.map(tell(false)), ...known.map(tell(true))], unasked };
}
