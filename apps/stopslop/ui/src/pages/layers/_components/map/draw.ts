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
type Stroke = Pick<Arrow, 'count' | 'color'> & ReturnType<typeof curve>;

const paint = (color: Color, alpha = 255) => `rgba(${color.join(',')},${alpha / 255})`;

// Selection determines endpoints. Zoom changes arrowheads, while panning only translates the canvas.
class Focus {
  private static readonly cache = new WeakMap<Layout, Focus>();
  private readonly arrows: Arrow[];
  private geometry?: { scale: number; strokes: Stroke[] };
  readonly near: Set<File> | null;

  static for({ layout, file, box }: Scene) {
    const subject = file ?? box;
    const active = this.cache.get(layout);
    if (active?.subject === subject) return active;
    const next = new Focus(layout, subject);
    this.cache.set(layout, next);
    return next;
  }

  private constructor(
    layout: Layout,
    private readonly subject: File | Box | null,
  ) {
    const { near, arrows } = subject ? selected(layout, subject) : overview(layout);
    this.near = near;
    this.arrows = arrows.slice(0, 3000).reverse();
  }

  strokes(scale: number) {
    if (this.geometry?.scale === scale) return this.geometry.strokes;
    const strokes = this.arrows.map(({ from, to, count, color }) => ({
      ...curve(from, to, scale),
      count,
      color,
    }));
    this.geometry = { scale, strokes };
    return strokes;
  }
}

function overview(layout: Layout) {
  const arrows: Arrow[] = [];
  for (const flow of layout.flows) {
    if (layout.up.has(flow)) arrows.push({ ...flow, color: 'critical' });
    else if (layout.plain.has(flow)) arrows.push({ ...flow, color: 'soft' });
  }
  arrows.sort((a, b) => b.count - a.count);
  return { near: null, arrows };
}

function selected(layout: Layout, subject: File | Box) {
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
  private readonly visible: (bounds: Rect) => boolean;

  constructor(
    private readonly ctx: CanvasRenderingContext2D,
    private readonly scene: Scene,
  ) {
    const { layout, scale } = scene;
    this.selection = Focus.for(scene);
    const { a, d, e, f } = ctx.getTransform();
    const left = -e / a - 16 / scale,
      right = (ctx.canvas.width - e) / a + 16 / scale;
    const top = -f / d - 16 / scale,
      bottom = (ctx.canvas.height - f) / d + 16 / scale;
    this.visible = ({ x, y, w, h }) => x + w >= left && x <= right && y + h >= top && y <= bottom;
    this.boxes = layout.boxes.filter(this.visible);
    for (const cell of layout.cells.values()) if (this.visible(cell)) this.cells.push(cell);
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
    const { near } = this.selection;
    for (const stroke of this.selection.strokes(scale)) {
      if (!this.visible(stroke)) continue;
      const { path, head, count, color } = stroke;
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
      const text = this.boxLabel(box.name, room);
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
      const text = this.fileLabel(file.path, room);
      if (!text) continue;
      ctx.fillStyle = near && !near.has(file) ? soft : ink;
      ctx.fillText(text, x * scale + 4, y * scale + Math.min(12, (h * scale) / 2));
    }
  }

  private fileLabel(path: string, room: number) {
    const name = path.slice(path.lastIndexOf('/') + 1);
    if (this.ctx.measureText(name).width <= room) return name;
    const [stem] = name.split('.');
    return stem && this.ctx.measureText(stem).width <= room ? stem : undefined;
  }

  private boxLabel(name: string, room: number) {
    const { ctx } = this;
    if (ctx.measureText(name).width <= room) return name;
    let text = name.slice(name.lastIndexOf('/') + 1);
    if (ctx.measureText(text).width <= room) return text;
    while (text && ctx.measureText(text + '…').width > room) text = text.slice(0, -1);
    return text ? text + '…' : '';
  }
}
