// What is in what: layers, their packages, what is inside those, and the files; or clusters,
// the packages they reach into, and the files of each. And what a box has to do with the
// packages around it.

import type { File, Link, Repo } from "./read";

export type Grouping = "package" | "cluster";

export type Box = {
  /** The same for the same box, whatever is hidden: a directory, or a layer's name. */
  key: string;
  name: string;
  /** Its layer, with those around it; none for a cluster. */
  layer: string | null;
  depth: number;
  /** Every file in it, however deep. */
  files: File[];
  /** Those that are in none of `boxes`. */
  own: File[];
  boxes: Box[];
  x: number;
  y: number;
  w: number;
  h: number;
};

/** How much one box uses another beside it. */
export type Flow = { from: Box; to: Box; count: number };

export type Tree = { root: Box; boxes: Box[]; flows: Flow[] };

export function tree(repo: Repo, by: Grouping, hidden: ReadonlySet<string>): Tree {
  const root = make("", "", null, 0);
  const chains = new Map<File, Box[]>();
  for (const file of repo.files) {
    if (file.test || hidden.has(file.layer)) continue;
    // What is tied to no file for certain is in no cluster.
    if (by === "cluster" && file.cluster === null) continue;
    const chain = [root];
    for (const step of by === "package" ? packages(file) : clusters(repo, file)) {
      const around = chain.at(-1) ?? root;
      let box = around.boxes.find((box) => box.key === step.key);
      if (!box) {
        box = make(step.key, step.name, step.layer, around.depth + 1);
        around.boxes.push(box);
      }
      chain.push(box);
    }
    for (const box of chain) box.files.push(file);
    chain.at(-1)?.own.push(file);
    chains.set(file, chain);
  }
  const flat = merge(root, chains);
  return { root, boxes: flat, flows: flows(chains) };
}

type Step = Pick<Box, "key" | "name" | "layer">;

/** A layer, the package by its path, and what is inside it by the rest of theirs. */
function packages(file: File): Step[] {
  const [{ layer: outer }] = file.places;
  let around = "";
  const inside = file.places.map(({ layer, instance }): Step => {
    const name = instance.startsWith(`${around}/`) ? instance.slice(around.length + 1) : instance;
    around = instance;
    return { key: instance, name, layer };
  });
  return [{ key: `layer ${outer}`, name: outer, layer: outer }, ...inside];
}

function clusters(repo: Repo, file: File): Step[] {
  const [{ layer, instance }] = file.places;
  const name = repo.clusters[file.cluster ?? -1] ?? "";
  const cluster = `around ${name}`;
  return [
    { key: `cluster ${file.cluster ?? ""}`, name: cluster, layer: null },
    { key: `${cluster} ${instance}`, name: instance, layer },
  ];
}

const make = (key: string, name: string, layer: string | null, depth: number): Box => {
  return { key, name, layer, depth, files: [], own: [], boxes: [], x: 0, y: 0, w: 0, h: 0 };
};

/**
 * Takes out boxes that are all there is in the one around them: `src` says nothing. A layer of
 * one package is that package.
 */
function merge(box: Box, chains: Map<File, Box[]>): Box[] {
  const [only, ...others] = box.boxes;
  if (only && !others.length && !box.own.length && box.depth > 0) {
    if (box.depth === 1 && box.layer !== null) {
      box.key = only.key;
      box.name = only.name;
    }
    box.boxes = only.boxes;
    box.own = only.own;
    for (const file of only.files) {
      const chain = chains.get(file);
      if (chain) chain.splice(chain.indexOf(only), 1);
    }
    return merge(box, chains);
  }
  return [...(box.depth ? [box] : []), ...box.boxes.flatMap((inner) => merge(inner, chains))];
}

/** What uses what, told of the outermost boxes that are not the same. */
function flows(chains: Map<File, Box[]>): Flow[] {
  const flows = new Map<Box, Map<Box, Flow>>();
  for (const [file, chain] of chains) {
    for (const { file: other, count } of file.uses) {
      const others = chains.get(other) ?? [];
      const at = chain.findIndex((box, depth) => box !== others[depth]);
      const [from, to] = [chain[at], others[at]];
      if (!from || !to) continue;
      const out = flows.get(from) ?? new Map<Box, Flow>();
      const flow = out.get(to) ?? { from, to, count: 0 };
      flow.count += count;
      flows.set(from, out.set(to, flow));
    }
  }
  return [...flows.values()].flatMap((out) => [...out.values()]);
}

/** The flows that say something others do not: one from a to c is left out with a to b to c. */
export function plain(flows: Flow[]): Set<Flow> {
  const uses = Map.groupBy(flows, (flow) => flow.from);
  const reaches = (from: Box, to: Box, seen: Set<Box>): boolean => {
    if (seen.has(from)) return false;
    seen.add(from);
    return (uses.get(from) ?? []).some((flow) => flow.to === to || reaches(flow.to, to, seen));
  };
  const implied = ({ from, to }: Flow) =>
    (uses.get(from) ?? []).some((flow) => flow.to !== to && reaches(flow.to, to, new Set([from])));
  return new Set(flows.filter((flow) => !implied(flow)));
}

/** A package, how often it is linked, and the files of it that are, the most first. */
export type Tie = { name: string; count: number; files: File[] };

/** The packages `box` uses, or is used by, itself left out. */
export function ties(box: Box, side: "uses" | "usedBy"): Tie[] {
  const inside = new Set(box.files);
  const links = box.files.flatMap((file) => file[side]);
  return tally(links.filter((link) => !inside.has(link.file)));
}

/** `links` by the package of the file each reaches, the most first. */
export function tally(links: Link[]): Tie[] {
  const packages = new Map<string, Map<File, number>>();
  for (const { file, count } of links) {
    const files = packages.get(file.home) ?? new Map<File, number>();
    packages.set(file.home, files.set(file, (files.get(file) ?? 0) + count));
  }
  const tie = ([name, files]: [string, Map<File, number>]): Tie => {
    const sorted = [...files].sort(([, a], [, b]) => b - a);
    const count = sorted.reduce((sum, [, count]) => sum + count, 0);
    return { name, count, files: sorted.map(([file]) => file) };
  };
  return [...packages].map(tie).sort((a, b) => b.count - a.count);
}
