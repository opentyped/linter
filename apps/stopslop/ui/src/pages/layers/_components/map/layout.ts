// Where boxes and files are drawn. A file is as large as it is long; a box is as large as
// what is in it. What a box uses is below it, as far down as it has to be.

import { hierarchy, treemap, treemapSquarify } from 'd3-hierarchy';

import type { File, Repo } from '@/api';

import { type Box, type Flow, type Grouping, plain, type Tree, tree } from './tree';

/** Where something is drawn: its corner nearest the origin, its width and its height. */
export type Rect = { x: number; y: number; w: number; h: number };

export type Cell = Rect & { file: File };

export type Layout = Tree & {
  cells: Map<File, Cell>;
  /** Flows that go against the order of the spec's layers. */
  up: Set<Flow>;
  /** Flows that no others imply. */
  plain: Set<Flow>;
};

/** The room for a box's name, and around what is in it. */
export const TITLE = 24;
const EDGE = 6;
/** Between boxes: more at the top, where the arrows need it. */
const GAPS = [56, 30, 18];
/** A file's room: some for its name, the rest for its lines. */
const area = (file: File) => 1900 + file.lines * 18;

export function arrange(repo: Repo, by: Grouping, hidden: ReadonlySet<string>): Layout {
  const all = tree(repo, by, hidden);
  const cells = new Map<File, Cell>();
  const place = ({ layer }: Box) => (layer === null ? 0 : repo.layers.indexOf(layer));
  // The spec has layers bottom up: one that uses a later one goes against it.
  const up = new Set(all.flows.filter(({ from, to }) => place(to) > place(from)));
  const down = by === 'package' ? all.flows.filter((flow) => !up.has(flow)) : [];
  size(all.root, rank(all.boxes, down));
  settle(all.root, 0, 0, cells);
  return { ...all, cells, up, plain: plain(all.flows) };
}

/** How deep below each box the last thing it uses is; of a circle, one use is left out. */
function rank(boxes: Box[], flows: Flow[]): Map<Box, number> {
  const uses = Map.groupBy(flows, (flow) => flow.from);
  const ranks = new Map<Box, number>();
  const visit = (box: Box, around: ReadonlySet<Box>): number => {
    const known = ranks.get(box);
    if (known !== undefined) return known;
    const inside = new Set([...around, box]);
    const below = (uses.get(box) ?? []).filter((flow) => !inside.has(flow.to));
    const rank = Math.max(0, ...below.map((flow) => visit(flow.to, inside) + 1));
    ranks.set(box, rank);
    return rank;
  };
  for (const box of boxes) visit(box, new Set());
  return ranks;
}

/** Sizes `box` and all in it, and places that in it. */
function size(box: Box, ranks: Map<Box, number>) {
  for (const inner of box.boxes) size(inner, ranks);
  const gap = GAPS[Math.min(box.depth, GAPS.length - 1)] ?? 0;
  const top = box.depth ? TITLE : 0;
  const files = box.own.reduce((sum, file) => sum + area(file), 0);
  const inside = box.boxes.reduce((sum, { w, h }) => sum + (w + gap) * (h + gap), 0);
  const widest = Math.max(0, ...box.boxes.map((inner) => inner.w));
  const maxWidth = Math.max(widest, Math.sqrt((files + inside) * (box.depth ? 1.6 : 3)));
  const levels = Map.groupBy(box.boxes, (child) => ranks.get(child) ?? 0);
  const descending = [...levels].sort(([a], [b]) => b - a);
  const rows = descending.flatMap(([, level]) => wrap(level, gap, maxWidth));
  let y = top + EDGE;
  let w = 0;
  for (const line of rows) {
    let x = EDGE;
    for (const inner of line) {
      Object.assign(inner, { x, y });
      x += inner.w + gap;
    }
    w = Math.max(w, x - gap - EDGE);
    y += Math.max(...line.map((inner) => inner.h)) + gap;
  }
  if (files) {
    w = Math.max(w, Math.min(maxWidth, Math.sqrt(files * 1.5)), box.name.length * 10 + 16);
    y += files / w;
  } else if (rows.length) y -= gap;
  box.w = w + 2 * EDGE;
  box.h = y + EDGE;
  center(box, w);
}

/** Pack siblings of one dependency rank into rows, largest area first. */
function wrap(level: Box[], gap: number, maxWidth: number): Box[][] {
  const sorted = level.toSorted((a, b) => b.w * b.h - a.w * a.h);
  const lines: Box[][] = [];
  let wide = 0;
  for (const box of sorted) {
    const line = lines.at(-1);
    if (line && wide + gap + box.w <= maxWidth) {
      line.push(box);
      wide += gap + box.w;
    } else {
      lines.push([box]);
      wide = box.w;
    }
  }
  return lines;
}

/** Puts each line of boxes in the middle of `w`. */
function center(box: Box, w: number) {
  const lines = Map.groupBy(box.boxes, (inner) => inner.y);
  for (const line of lines.values()) {
    const right = Math.max(...line.map((inner) => inner.x + inner.w));
    for (const inner of line) inner.x += (w + EDGE - right) / 2;
  }
}

/** Moves `box` to where it is from the origin, and gives its files the room below the rest. */
function settle(box: Box, x: number, y: number, cells: Map<File, Cell>) {
  box.x += x;
  box.y += y;
  for (const inner of box.boxes) settle(inner, box.x, box.y, cells);
  if (!box.own.length) return;
  const bottom = Math.max(box.y + (box.depth ? TITLE : 0), ...box.boxes.map((b) => b.y + b.h + 10));
  const [w, h] = [box.w - 2 * EDGE, box.y + box.h - EDGE - bottom];
  type Item = { file?: File; children?: Item[] };
  const items = hierarchy<Item>({ children: box.own.map((file) => ({ file })) })
    .sum(({ file }) => (file ? area(file) : 0))
    .sort((a, b) => (b.value ?? 0) - (a.value ?? 0));
  const map = treemap<Item>().tile(treemapSquarify.ratio(1.2)).size([w, h]).paddingInner(3);
  for (const { data, x0, y0, x1, y1 } of map(items).leaves()) {
    const cell = { x: box.x + EDGE + x0, y: bottom + y0, w: x1 - x0, h: y1 - y0 };
    if (data.file) cells.set(data.file, { file: data.file, ...cell });
  }
}
