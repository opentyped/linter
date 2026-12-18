// The repository as the server tells it: its map, and what is wrong with it.

import type * as map from "./map";
import type { Finding, Report } from "./report";

/** Something wrong; `known` when it was accepted before, and is not new. */
export type Problem = Finding & { known: boolean };

/** `sure`: it is that file, and not just something in its package. */
export type Link = { file: File; count: number; sure: boolean };

export type File = Omit<map.File, "places"> & {
  /** Outermost first: the package, then what is inside it. */
  places: [map.Place, ...map.Place[]];
  /** The innermost layer, with those around it. */
  layer: string;
  /** The package it is in. */
  home: string;
  uses: Link[];
  usedBy: Link[];
};

export type Repo = Omit<map.Map, "files" | "links"> & {
  /** The package each is around: the one whose files the others name most. */
  clusters: string[];
  files: File[];
  byPath: Map<string, File>;
};

/** Where the server tells it. */
export const MAP = "/map.json";
// linter:allow once -- the page and its server each name the address between them
export const PROBLEMS = "/problems.json";

const NONE = "no layer";

/** The repository as it is now; an error is what is wrong with its spec. */
export async function load(): Promise<Repo> {
  const { links, files: told, layers, ...rest } = (await read(MAP)) as map.Map;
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
  for (let at = 0; at < links.length; at += 4) {
    const [from, to] = [files[links[at] ?? -1], files[links[at + 1] ?? -1]];
    const [count, sure] = [links[at + 2] ?? 0, links[at + 3] === 1];
    if (!from || !to) continue;
    from.uses.push({ file: to, count, sure });
    to.usedBy.push({ file: from, count, sure });
  }
  const byPath = new Map(files.map((file) => [file.path, file]));
  return { ...rest, layers: [...layers, NONE], clusters: centers(files), files, byPath };
}

function centers(files: File[]): string[] {
  const named: Map<string, number>[] = [];
  for (const { cluster, home, usedBy } of files) {
    if (cluster === null) continue;
    const packages = (named[cluster] ??= new Map<string, number>());
    const count = usedBy.reduce((sum, link) => sum + link.count, 0);
    packages.set(home, (packages.get(home) ?? 0) + count);
  }
  const most = (packages: Map<string, number>) => [...packages].sort(([, a], [, b]) => b - a)[0];
  return named.map((packages) => most(packages)?.[0] ?? "");
}

/** What is wrong with it: this runs every rule, and whatever tools the spec names. */
export async function check(): Promise<Problem[]> {
  const { findings, known } = (await read(PROBLEMS)) as Report;
  const tell = (accepted: boolean) => (one: Finding) => ({ ...one, known: accepted });
  return [...findings.map(tell(false)), ...known.map(tell(true))];
}

async function read(path: string): Promise<unknown> {
  const answer = await fetch(path);
  if (!answer.ok) throw new Error(await answer.text());
  return answer.json();
}
