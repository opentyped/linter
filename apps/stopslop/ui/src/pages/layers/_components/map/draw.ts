import type { File } from '@/api';
import { type Color, fontFamily, type Theme } from '@/theme';

import { type Connection, connections, type Direction } from './connections';
import { curve } from './curve';
import { type Cell, type Layout, type Rect, TITLE, titleHeight } from './layout';
import type { Box } from './tree';

export type Picked = { file: File | null; box: Box | null };

export type Scene = Picked & {
  layout: Layout;
  theme: Theme;
  wrong: ReadonlySet<string>;
  scale: number;
  hover?: Rect;
};

type Arrow = { from: Rect; to: Rect; count: number; color: keyof Omit<Theme, 'layers'> };
type Focus = { near: Set<File> | null; arrows: Arrow[] };

const paint = (color: Color, alpha = 255) => `rgba(${color.join(',')},${alpha / 255})`;
const cached = new WeakMap<Layout, Picked & Focus>();

// Zoom, hovering and panning never change the endpoints of a selection.
function focus({ layout, file, box }: Scene): Focus {
  const last = cached.get(layout);
  if (last?.file === file && last.box === box) return last;
  const subject = file ?? box;
  const result = subject ? selected(layout, subject) : overview(layout);
  cached.set(layout, { ...result, file, box });
  return result;
}

function overview(layout: Layout): Focus {
  const arrows: Arrow[] = [];
  for (const flow of layout.flows) {
    if (layout.up.has(flow)) arrows.push({ ...flow, color: 'critical' });
    else if (layout.plain.has(flow)) arrows.push({ ...flow, color: 'soft' });
  }
  arrows.sort((a, b) => b.count - a.count);
  return { near: null, arrows };
}

function selected(layout: Layout, subject: File | Box): Focus {
  const file = 'path' in subject;
  const self = file ? layout.cells.get(subject) : subject;
  if (!self) return { near: null, arrows: [] };

  const near = new Set(file ? [subject] : subject.files);
  const arrows: Arrow[] = [];
  for (const side of ['usedBy', 'uses'] as const) {
    for (const { target, count, references } of links(layout, subject, side)) {
      const other = 'path' in target ? layout.cells.get(target) : target;
      if (!other) continue;
      for (const tie of references) near.add(tie.file);
      if (side === 'uses') arrows.push({ from: self, to: other, count, color: 'ink' });
      else arrows.push({ from: other, to: self, count, color: 'focus' });
    }
  }
  return { near, arrows };
}

function links(layout: Layout, subject: File | Box, side: Direction): Connection[] {
  if (!('path' in subject)) return connections(layout, subject, side);
  return subject[side]
    .filter((tie) => tie.sure)
    .map((tie) => ({
      target: tie.file,
      count: tie.count,
      references: [{ ...tie, local: subject }],
    }));
}

export function draw(ctx: CanvasRenderingContext2D, scene: Scene): void {
  ctx.save();
  try {
    new Frame(ctx, scene).draw();
  } finally {
    ctx.restore();
  }
}

class Frame {
  private readonly boxes: Box[];
  private readonly cells: Cell[] = [];
  private readonly selection: Focus;

  constructor(
    private readonly ctx: CanvasRenderingContext2D,
    private readonly scene: Scene,
  ) {
    const { layout, scale } = scene;
    this.selection = focus(scene);
    const { a, d, e, f } = ctx.getTransform();
    const left = -e / a - 16 / scale,
      right = (ctx.canvas.width - e) / a + 16 / scale;
    const top = -f / d - 16 / scale,
      bottom = (ctx.canvas.height - f) / d + 16 / scale;
    const visible = ({ x, y, w, h }: Rect) =>
      x + w >= left && x <= right && y + h >= top && y <= bottom;
    this.boxes = layout.boxes.filter(visible);
    for (const cell of layout.cells.values()) if (visible(cell)) this.cells.push(cell);
  }

  draw() {
    const { ctx } = this;
    const { file, box, hover, theme, scale, layout } = this.scene;
    this.backdrop();
    this.tiles();
    this.arrows();
    const selected = file ? layout.cells.get(file) : box;
    if (hover && hover !== selected) {
      ctx.lineWidth = 1.6 / scale;
      ctx.strokeStyle = paint(theme.focus);
      ctx.strokeRect(hover.x, hover.y, hover.w, hover.h);
    }
    if (selected) {
      const { x, y, w, h } = selected;
      ctx.lineWidth = 3 / scale;
      ctx.strokeStyle = paint(theme.ink);
      ctx.strokeRect(x, y, w, h);
    }
    this.names();
  }

  private backdrop() {
    const { ctx, boxes } = this;
    const { theme, scale } = this.scene;
    for (const box of boxes) {
      const { x, y, w, h, layer } = box;
      const hue = layer === null ? undefined : theme.layers.get(layer);
      ctx.fillStyle = paint(theme.surface);
      ctx.fillRect(x, y, w, h);
      ctx.lineWidth = 1 / scale;
      ctx.strokeStyle = paint(hue ?? theme.edge, hue ? 150 : 220);
      ctx.strokeRect(x, y, w, h);
      ctx.fillStyle = paint(hue ?? theme.soft, 200);
      const mark = Math.min(14 / scale, titleHeight(box) * 0.6);
      if (w * scale > 30)
        ctx.fillRect(x + 8 / scale, y + (titleHeight(box) - mark) / 2, 3 / scale, mark);
    }
  }

  private tiles() {
    const { ctx, cells } = this;
    const { theme, wrong, scale } = this.scene;
    const { near } = this.selection;
    for (const cell of cells) {
      const { file, x, y, w, h } = cell;
      const hue = theme.layers.get(file.layer) ?? theme.soft;
      const highlighted = !near || near.has(file);
      const gap = Math.min(1.3 / scale, w / 10, h / 10);
      ctx.fillStyle = paint(hue, highlighted ? 57 : 12);
      ctx.fillRect(x + gap, y + gap, w - 2 * gap, h - 2 * gap);
      if (wrong.has(file.path)) {
        ctx.lineWidth = Math.min(1.6 / scale, w / 4, h / 4);
        ctx.strokeStyle = paint(theme.critical, highlighted ? 255 : 65);
        ctx.strokeRect(x + gap, y + gap, w - 2 * gap, h - 2 * gap);
      }
    }
  }

  private arrows() {
    const { ctx } = this;
    const { scale, theme } = this.scene;
    const { arrows, near } = this.selection;
    for (const { from, to, count, color } of arrows.slice(0, 3000).reverse()) {
      const { path, head } = curve(from, to, scale);
      const strong = near !== null || color === 'critical';
      ctx.lineWidth = Math.min(strong ? 3.2 : 2, 1 + Math.sqrt(count) / 4) / scale;
      ctx.strokeStyle = paint(theme[color], strong ? 206 : 130);
      ctx.stroke(path);
      ctx.fillStyle = paint(theme[color], strong ? 255 : 190);
      ctx.fill(head);
    }
  }

  private names() {
    const { ctx, boxes } = this;
    const { theme, scale } = this.scene;
    ctx.scale(1 / scale, 1 / scale);
    ctx.textBaseline = 'middle';
    ctx.textAlign = 'left';
    const ink = paint(theme.ink);
    const soft = paint(theme.soft);
    for (const box of boxes) {
      const room = box.w * scale - 23;
      const height = titleHeight(box) * scale;
      if (height < 11 || room < 12) continue;
      const size = box.depth === 1 ? 14 : 12;
      ctx.font = `600 ${size}px ${fontFamily}`;
      const x = box.x * scale + 16;
      const y = box.y * scale + height / 2;
      ctx.fillStyle = ink;
      const text = label(ctx, box.name, room);
      if (text) ctx.fillText(text, x, y);
      if (room < 110) continue;
      const width = ctx.measureText(text).width;
      const count = box.files.length;
      const note = `${count.toLocaleString()} ${count === 1 ? 'file' : 'files'}`;
      ctx.font = `400 11px ${fontFamily}`;
      ctx.fillStyle = soft;
      if (ctx.measureText(note).width + width + 10 <= room) ctx.fillText(note, x + width + 10, y);
    }
    if (TITLE * scale >= 13) this.fileNames();
  }

  private fileNames() {
    const { ctx, cells } = this;
    const { theme, scale } = this.scene;
    const ink = paint(theme.ink);
    const soft = paint(theme.soft);
    ctx.font = `500 11px ${fontFamily}`;
    const { near } = this.selection;
    for (const { file, x, y, w, h } of cells) {
      const room = w * scale - Math.min(8, 8 * scale);
      if (h * scale < 16 || room < 16) continue;
      const name = file.path.slice(file.path.lastIndexOf('/') + 1);
      const text = ctx.measureText(name).width <= room ? name : name.split('.')[0];
      if (!text || ctx.measureText(text).width > room) continue;
      ctx.fillStyle = near && !near.has(file) ? soft : ink;
      ctx.fillText(text, x * scale + 4, y * scale + Math.min(12, (h * scale) / 2));
    }
  }
}

function label(ctx: CanvasRenderingContext2D, name: string, room: number) {
  if (ctx.measureText(name).width <= room) return name;
  let text = name.slice(name.lastIndexOf('/') + 1);
  if (ctx.measureText(text).width <= room) return text;
  while (text && ctx.measureText(text + '…').width > room) text = text.slice(0, -1);
  return text ? text + '…' : '';
}
