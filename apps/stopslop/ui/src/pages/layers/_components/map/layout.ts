// Lay out sibling groups in dependency order. Divide the available rectangle along
// its longer side so a long chain can turn a corner instead of shrinking the map.
import { hierarchy, treemap, treemapBinary, treemapSquarify } from 'd3-hierarchy';

import type { File, Repo } from '@/api';

import { type Box, type Flow, type Grouping, plain, type Tree, tree } from './tree';

export type Rect = { x: number; y: number; w: number; h: number };

export type Size = Pick<Rect, 'w' | 'h'>;

export type Cell = Rect & { file: File };

export type Layout = Tree & {
  cells: Map<File, Cell>;
  /** Flows that go against the order of the spec's layers. */
  up: Set<Flow>;
  /** Flows that no others imply. */
  plain: Set<Flow>;
};

export const TITLE = 30;
const EDGE = 7;

export function titleHeight(box: Box) {
  if (!box.depth) return 0;
  const room = Math.sqrt((box.w * box.h) / box.files.length);
  return Math.min(TITLE, Math.max(17, room), box.h * 0.44);
}

// A small allowance keeps short files selectable alongside long ones.
const weight = (file: File) => 110 + file.lines;

export function arrange(
  repo: Repo,
  by: Grouping,
  hidden: ReadonlySet<string>,
  size?: Size,
): Layout {
  const all = tree(repo, by, hidden);
  const cells = new Map<File, Cell>();
  const place = ({ layer }: Box) => (layer === null ? 0 : repo.layers.indexOf(layer));
  const up = new Set(all.flows.filter(({ from, to }) => place(to) > place(from)));
  const down = by === 'package' ? all.flows.filter((flow) => !up.has(flow)) : [];
  const { root } = all;
  const area = root.files.reduce((sum, file) => sum + weight(file), 0) * 18;
  root.w = size ? Math.max(1, size.w - 40) : Math.sqrt(area * 1.6) + EDGE * 2;
  root.h = size ? Math.max(1, size.h - 40) : Math.sqrt(area / 1.6) + TITLE + EDGE;
  const density = Math.sqrt((root.w * root.h) / Math.max(1, all.root.files.length));
  const spacing = Math.max(0.24, Math.min(1, density / 62));
  placeGroups(root, rank(all.boxes, down), cells, spacing);
  return { ...all, cells, up, plain: plain(all.flows) };
}

/** How far above the last thing each box uses it is. Break cycles on the way down. */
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

type Part = { box?: Box; weight: number; children?: Part[] };

function parts(box: Box, ranks: Map<Box, number>) {
  const area = (files: File[]) => files.reduce((sum, file) => sum + weight(file), 0);
  const level = (part: Part) => (part.box && ranks.get(part.box)) ?? 0;
  const groups: Part[] = box.boxes.map((item) => ({
    box: item,
    weight: area(item.files) + 800 + item.boxes.length * 350,
  }));
  // The files directly inside this box share one uninterrupted region.
  if (box.own.length) groups.push({ weight: area(box.own) });
  return groups.sort((a, b) => level(b) - level(a) || b.weight - a.weight);
}

function placeGroups(box: Box, ranks: Map<Box, number>, cells: Map<File, Cell>, spacing: number) {
  const top = titleHeight(box);
  const edge = box.depth ? Math.min(EDGE * spacing, box.w / 10, box.h / 10) : 0;
  const x = box.x + edge;
  const y = box.y + top;
  const w = box.w - 2 * edge;
  const h = box.h - top - edge;
  if (!box.boxes.length) {
    placeFiles(box.own, { x, y, w, h }, cells);
    return;
  }

  const items = hierarchy<Part>({ children: parts(box, ranks), weight: 0 }).sum((p) => p.weight);
  const gap = (box.depth === 0 ? 32 : box.depth === 1 ? 22 : 12) * spacing;
  const map = treemap<Part>().tile(treemapBinary).size([w, h]);
  for (const { data, x0, y0, x1, y1 } of map(items).leaves()) {
    // Limit padding per tile. Even a very small tile must survive for zoom and hit testing.
    const inset = Math.min(gap / 2, (x1 - x0) / 8, (y1 - y0) / 8);
    const left = x0 === 0 ? 0 : inset;
    const above = y0 === 0 ? 0 : inset;
    const rect = {
      x: x + x0 + left,
      y: y + y0 + above,
      w: x1 - x0 - left - (x1 === w ? 0 : inset),
      h: y1 - y0 - above - (y1 === h ? 0 : inset),
    };
    if (!data.box) placeFiles(box.own, rect, cells);
    else {
      Object.assign(data.box, rect);
      placeGroups(data.box, ranks, cells, spacing);
    }
  }
}

type Item = { file?: File; children?: Item[] };

function placeFiles(files: File[], rect: Rect, cells: Map<File, Cell>) {
  if (!files.length) return;
  const { x, y, w, h } = rect;
  const items = hierarchy<Item>({ children: files.map((file) => ({ file })) })
    .sum(({ file }) => (file ? weight(file) : 0))
    .sort((a, b) => (b.value ?? 0) - (a.value ?? 0));
  // Give file names more horizontal room, keeping the hit area of a tiny file intact.
  const stretch = 1.8;
  const map = treemap<Item>()
    .tile(treemapSquarify.ratio(1.2))
    .size([w / stretch, h]);
  for (const { data, x0, y0, x1, y1 } of map(items).leaves()) {
    const cell = { x: x + x0 * stretch, y: y + y0, w: (x1 - x0) * stretch, h: y1 - y0 };
    if (data.file) cells.set(data.file, { file: data.file, ...cell });
  }
}
