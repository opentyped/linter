// What the GPU draws, back to front: for each depth its arrows, then its boxes over them,
// then the files, what is looked at, and the names there is room for.

import type { PickingInfo } from "@deck.gl/core";
import { PathLayer, SolidPolygonLayer, TextLayer } from "@deck.gl/layers";

import type { Box, Flow } from "../../repo/box";
import { type Cell, type Layout, type Rect, TITLE } from "../../repo/layout";
import type { File, Link } from "../../repo/read";
import type { Color, Theme } from "../../repo/theme";
import { curve, type Point } from "./curve";

/** The most arrows and names worth drawing: more are noise, whatever the machine can do. */
const FLOWS = 3000;
const NAMES = 6000;
/** The smallest letters that can be read. */
const SMALLEST = 6;

/** What is drawn: the map, its colors, and what is looked at. */
export type Scene = {
  layout: Layout;
  theme: Theme;
  /** The files something is wrong with. */
  wrong: ReadonlySet<string>;
  file: File | null;
  /** The box whose arrows are shown. */
  box: Box | null;
  /** Pixels in a unit. */
  scale: number;
};

/** What is looked at: a file, a box, or all. */
export type Picked = { file: File | null; box: Box | null };

export function draw(scene: Scene) {
  const { layout, file, box } = scene;
  const near = box && !file ? beside(layout, box) : null;
  const depths = Math.max(0, ...layout.boxes.map((box) => box.depth));
  const back = Array.from({ length: depths }, (_, at) => [
    ...arrows(scene, at + 1),
    ...boxes(scene, at + 1, near),
  ]);
  return [
    ...back.flat(),
    ...cells(scene, near),
    ...(file ? links(scene, file) : []),
    ...names(scene),
  ];
}

/** The file at the point of `info` and the innermost box around it, or the box there. */
export function pick({ layer, object }: PickingInfo, layout: Layout): Picked {
  if (layer?.id === "cells" && object) {
    const { file } = object as Cell;
    return { file, box: layout.boxes.findLast((box) => box.files.includes(file)) ?? null };
  }
  return { file: null, box: layer?.id.startsWith("fill") && object ? (object as Box) : null };
}

/** `box`, what is in it and around it, and what it uses or is used by. */
function beside({ flows, boxes }: Layout, box: Box): ReadonlySet<File> {
  const ends = flows.flatMap(({ from, to }) => (from === box ? [to] : to === box ? [from] : []));
  return new Set([box, ...ends.filter((end) => boxes.includes(end))].flatMap((box) => box.files));
}

const corners = ({ x, y, w, h }: Rect): Point[] => [
  [x, y],
  [x + w, y],
  [x + w, y + h],
  [x, y + h],
];

const faint = (scene: Scene, files: File[], near: ReadonlySet<File> | null) =>
  scene.file !== null || (near !== null && !files.some((file) => near.has(file)));

function boxes(scene: Scene, depth: number, near: ReadonlySet<File> | null) {
  const { layout, theme } = scene;
  const hue = (box: Box) =>
    box.layer === null ? theme.edge : (theme.layers.get(box.layer) ?? theme.edge);
  const data = layout.boxes.filter((box) => box.depth === depth);
  return [
    // What is behind is told by this fill, so that the arrows of this depth pass under boxes.
    new SolidPolygonLayer<Box>({
      id: `fill ${depth}`,
      data,
      getPolygon: corners,
      getFillColor: theme.surface,
      pickable: true,
      updateTriggers: { getFillColor: theme },
    }),
    new PathLayer<Box>({
      id: `boxes ${depth}`,
      data,
      getPath: (box) => [...corners(box), [box.x, box.y]],
      getColor: (box) => [...hue(box), faint(scene, box.files, near) ? 60 : 255],
      getWidth: scene.box && !scene.file ? (box: Box) => (box === scene.box ? 3 : 1.3) : 1.3,
      widthUnits: "pixels",
      updateTriggers: { getColor: [theme, near, scene.file], getWidth: scene.box },
    }),
  ];
}

function arrows(scene: Scene, depth: number) {
  const { layout, theme, box, file } = scene;
  const mine = ({ from, to }: Flow) => from === box || to === box;
  const data = layout.flows
    .filter((flow) => flow.from.depth === depth)
    // All of them for what is looked at; else those that say something of their own.
    .filter((flow) => mine(flow) || layout.up.has(flow) || layout.plain.has(flow))
    .toSorted((a, b) => Number(mine(b)) - Number(mine(a)) || b.count - a.count)
    .slice(0, FLOWS)
    .map((flow) => ({ flow, ...curve(flow) }));
  type One = (typeof data)[number];
  const color = ({ flow }: One): [...Color, number] => {
    if (file) return [...theme.edge, 40];
    if (box && mine(flow)) return [...(flow.from === box ? theme.ink : theme.focus), 255];
    if (layout.up.has(flow)) return [...theme.critical, box ? 60 : 255];
    return [...theme.edge, box ? 40 : 190];
  };
  const updateTriggers = { getColor: [theme, box, file], getFillColor: [theme, box, file] };
  return [
    new PathLayer<One>({
      id: `arrows ${depth}`,
      data,
      getPath: (one) => one.path,
      getColor: color,
      getWidth: (one) => one.wide,
      widthMinPixels: 0.6,
      updateTriggers,
    }),
    new SolidPolygonLayer<One>({
      id: `heads ${depth}`,
      data,
      getPolygon: (one) => one.head,
      getFillColor: color,
      updateTriggers,
    }),
  ];
}

function cells(scene: Scene, near: ReadonlySet<File> | null) {
  const { layout, theme, wrong, file } = scene;
  const data = [...layout.cells.values()];
  const tied = new Set(file && [file, ...[...file.uses, ...file.usedBy].map((link) => link.file)]);
  const shown = (cell: Cell) => (file ? tied.has(cell.file) : !near || near.has(cell.file));
  const hue = (cell: Cell) => theme.layers.get(cell.file.layer) ?? theme.soft;
  const fill = (cell: Cell): [...Color, number] => [...hue(cell), shown(cell) ? 70 : 16];
  const bad = data.filter((cell) => wrong.has(cell.file.path));
  return [
    new SolidPolygonLayer<Cell>({
      id: "cells",
      data,
      getPolygon: corners,
      getFillColor: fill,
      pickable: true,
      updateTriggers: { getFillColor: [theme, near, file] },
    }),
    new PathLayer<Cell>({
      id: "wrong",
      data: bad,
      getPath: (cell) => [...corners(cell), [cell.x, cell.y]],
      getColor: (cell) => [...theme.critical, shown(cell) ? 255 : 60],
      getWidth: 1.8,
      widthUnits: "pixels",
      updateTriggers: { getColor: [theme, near, file] },
    }),
  ];
}

/** Lines from `file` to what it uses, and to it from what uses it. */
function links({ layout, theme }: Scene, file: File) {
  const self = layout.cells.get(file);
  if (!self) return [];
  const middle = ({ x, y, w, h }: Rect): Point => [x + w / 2, y + h / 2];
  const near = (links: Link[]) =>
    links.filter((link) => link.sure).flatMap((link) => layout.cells.get(link.file) ?? []);
  const line = (id: string, data: Cell[], color: Color) =>
    new PathLayer<Cell>({
      id,
      data,
      getPath: (cell) => [middle(self), middle(cell)],
      getColor: color,
      getWidth: 1.5,
      widthUnits: "pixels",
      updateTriggers: { getPath: file, getColor: theme },
    });
  return [
    line("used by", near(file.usedBy), theme.focus),
    line("uses", near(file.uses), theme.ink),
    new PathLayer<Cell>({
      id: "self",
      data: [self],
      getPath: (cell) => [...corners(cell), [cell.x, cell.y]],
      getColor: theme.ink,
      getWidth: 3,
      widthUnits: "pixels",
      updateTriggers: { getPath: file, getColor: theme },
    }),
  ];
}

type Name = { text: string; x: number; y: number; size: number; strong: boolean };

/** The names of boxes there is room for: in a line of their own, or written over what is inside. */
function titles({ layout, scale }: Scene): { inside: Name[]; over: Name[] } {
  const named = layout.boxes.flatMap((box) => {
    const strong = box.depth === 1;
    const full = strong ? 13 : 11;
    const last = box.name.split("/").at(-1) ?? "";
    // The size its width leaves room for: the whole name at full size, or the last of it at any
    // that can be read.
    const room = (text: string) => (box.w * scale) / (text.length * 0.6);
    const [text, size] =
      room(box.name) >= full ? [box.name, full] : [last, Math.min(full, room(last))];
    return size >= SMALLEST ? [{ box, text, size, strong }] : [];
  });
  if (TITLE * scale >= 13) {
    const inside = named.map(({ box, ...name }) => {
      return { ...name, x: box.x + 7, y: box.y + TITLE / 2 + 2 };
    });
    return { inside, over: [] };
  }
  // Written over the files inside; over the edge of a box that has boxes with names of theirs.
  const over = named.map(({ box, ...name }) => {
    return { ...name, x: box.x + box.w / 2, y: box.boxes.length ? box.y : box.y + box.h / 2 };
  });
  return { inside: [], over };
}

/** The names of files that fit in their cells. */
function files({ layout, scale }: Scene): Name[] {
  const named = [...layout.cells.values()].flatMap(({ file, x, y, w, h }) => {
    const name = file.path.split("/").at(-1) ?? "";
    const fit = (text: string) => h * scale >= 14 && text.length * 6.2 + 8 <= w * scale;
    const text = [name, name.split(".")[0] ?? ""].find(fit);
    return text ? [{ text, x: x + 4, y: y + 4 + 6 / scale, size: 11, strong: false }] : [];
  });
  return named.slice(0, NAMES);
}

function names(scene: Scene) {
  const { theme } = scene;
  const { inside, over } = titles(scene);
  const layer = (id: string, data: Name[], centered: boolean) =>
    new TextLayer<Name>({
      id,
      data,
      characterSet: "auto",
      fontFamily: "system-ui, sans-serif",
      fontWeight: centered ? 600 : 500,
      getText: (name) => name.text,
      getPosition: (name) => [name.x, name.y],
      getSize: (name) => name.size,
      getColor: theme.ink,
      getTextAnchor: centered ? "middle" : "start",
      getAlignmentBaseline: "center",
      background: centered,
      getBackgroundColor: [...theme.surface, 225],
      backgroundPadding: [4, 2],
      updateTriggers: { getColor: theme, getBackgroundColor: theme },
    });
  return [
    layer("names", over.length ? [] : [...inside, ...files(scene)], false),
    layer("names over", over, true),
  ];
}
