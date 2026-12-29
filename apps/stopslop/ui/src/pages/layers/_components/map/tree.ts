// What is in what: layers, their packages, what is inside those, and the files; or clusters,
// the packages they reach into, and the files of each. And what a box has to do with the
// packages around it.

import type { File, Repo } from '@/api';

export type Grouping = 'package' | 'cluster';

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

export type Tree = { root: Box; boxes: Box[]; flows: Flow[]; chains: Map<File, Box[]> };

export function tree(repo: Repo, by: Grouping, hidden: ReadonlySet<string>): Tree {
  const root = make('', '', null, 0);
  const chains = new Map<File, Box[]>();
  for (const file of repo.files) {
    if (file.test) continue;
    // What is tied to no file for certain is in no cluster.
    if (by === 'cluster' && file.cluster === null) continue;
    const chain = [root];
    for (const step of by === 'package' ? packages(file) : clusters(repo, file)) {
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
  if (hidden.size) prune([root, ...flat], chains, hidden);
  const boxes = flat.filter((box) => box.files.length);
  return { root, boxes, flows: flows(chains), chains };
}

// Collapse redundant wrappers before filtering so hiding a sibling cannot
// rename a selected group or break its address.
function prune(boxes: Box[], chains: Map<File, Box[]>, hidden: ReadonlySet<string>) {
  const visible = (file: File) => !hidden.has(file.layer);
  for (const file of chains.keys()) if (!visible(file)) chains.delete(file);
  for (const box of boxes.reverse()) {
    box.files = box.files.filter(visible);
    box.own = box.own.filter(visible);
    box.boxes = box.boxes.filter((inner) => inner.files.length);
  }
}

type Step = Pick<Box, 'key' | 'name' | 'layer'>;

/** A layer, the package by its path, and what is inside it by the rest of theirs. */
function packages(file: File): Step[] {
  const [{ layer: outer }] = file.places;
  let around = '';
  const inside = file.places.map(({ layer, instance }): Step => {
    const name = instance.startsWith(`${around}/`) ? instance.slice(around.length + 1) : instance;
    around = instance;
    return { key: instance, name, layer };
  });
  return [{ key: `layer ${outer}`, name: outer, layer: outer }, ...inside];
}

function clusters(repo: Repo, file: File): Step[] {
  const [{ layer, instance }] = file.places;
  const name = repo.clusters[file.cluster ?? -1] ?? '';
  const id = file.cluster ?? 0;
  const key = `cluster ${id}`;
  return [
    { key, name: `${id + 1} · ${name}`, layer: null },
    { key: `${key} ${instance}`, name: instance, layer },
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

type Component = { uses: Set<Component> };

/** Keep every flow within a cycle. Only omit shortcuts between components. */
export function plain(flows: Flow[]): Set<Flow> {
  const outgoing = Map.groupBy(flows, (flow) => flow.from);
  const groups = new Map<Box, Component>();
  const collect = (box: Box) => {
    const members = new Set([box]);
    const uses = new Set<Component>();
    for (const member of members) {
      for (const { to } of outgoing.get(member) ?? []) {
        const target = groups.get(to);
        if (target) uses.add(target);
        else members.add(to);
      }
    }
    removeShortcuts(uses);
    const group = { uses };
    for (const member of members) groups.set(member, group);
  };
  // Kosaraju's second pass visits dependencies first. Any unassigned box
  // reachable from here must belong to the same component.
  for (const box of dependencyOrder(flows)) {
    if (!groups.has(box)) collect(box);
  }
  const visible = ({ from, to }: Flow) => {
    const source = groups.get(from);
    const target = groups.get(to);
    return source === target || (target && source?.uses.has(target));
  };
  return new Set(flows.filter(visible));
}

/** Reverse finish order of a depth-first walk against the arrows. */
function dependencyOrder(flows: Flow[]): Box[] {
  const incoming = Map.groupBy(flows, (flow) => flow.to);
  const seen = new Set<Box>();
  const order: Box[] = [];
  for (const start of incoming.keys()) {
    if (seen.has(start)) continue;
    const stack: Box[] = [];
    let box: Box | undefined = start;
    while (box) {
      seen.add(box);
      const edge = incoming.get(box)?.pop();
      if (!edge) {
        order.push(box);
        box = stack.pop();
      } else if (!seen.has(edge.from)) {
        stack.push(box);
        box = edge.from;
      }
    }
  }
  return order.reverse();
}

function removeShortcuts(uses: Set<Component>) {
  if (uses.size < 2) return;
  const reachable = new Set(uses);
  for (const target of reachable) {
    for (const indirect of target.uses) {
      uses.delete(indirect);
      if (uses.size === 1) return;
      reachable.add(indirect);
    }
  }
}
