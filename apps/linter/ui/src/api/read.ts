// The repository as the server tells it: its map, and what is wrong with it.

import type { File, Problem, Repo } from "@/api";
import { request } from "./http";
import { clusters } from "./cluster";
import type * as map from "./map";
import type { Finding, Report } from "./report";

/** Where the server tells it. */
export const MAP = "/map.json";
// linter:allow once -- the client and Rust server share this route
export const PROBLEMS = "/problems.json";

const NONE = "no layer";

/** The repository as it is now; an error is what is wrong with its spec. */
export async function load(): Promise<Repo> {
  const { ties, files: told, layers, ...rest } = await request<map.Map>(MAP);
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
  const { findings, known, unasked } = await request<Report>(PROBLEMS);
  const tell = (accepted: boolean) => (one: Finding) => ({ ...one, known: accepted });
  return { problems: [...findings.map(tell(false)), ...known.map(tell(true))], unasked };
}
