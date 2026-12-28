import type { File, Tie } from '@/api';
import { type Color, fontFamily, type Theme } from '@/theme';

import { curve } from './curve';
import { type Cell, type Layout, type Rect, TITLE } from './layout';
import type { Box, Flow } from './tree';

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

/** `box`, what is in it and around it, and what it uses or is used by. */
function beside({ flows, boxes }: Layout, box: Box): ReadonlySet<File> {
  const ends = flows.flatMap(({ from, to }) => (from === box ? [to] : to === box ? [from] : []));
  return new Set([box, ...ends.filter((end) => boxes.includes(end))].flatMap((box) => box.files));
}

const paint = (color: Color, alpha = 255) => `rgba(${color.join(',')},${alpha / 255})`;

// Panning and zooming leave the order and geometry of the arrows alone.
const paths = new WeakMap<Flow, ReturnType<typeof curve>>();
const ordered = new WeakMap<Layout, { box: Box | null; depths: Map<number, Flow[]> }>();

function flows(layout: Layout, box: Box | null) {
  const last = ordered.get(layout);
  if (last?.box === box) return last.depths;
  const mine = ({ from, to }: Flow) => from === box || to === box;
  const depths = Map.groupBy(
    layout.flows.filter((flow) => mine(flow) || layout.up.has(flow) || layout.plain.has(flow)),
    (flow) => flow.from.depth,
  );
  for (const group of depths.values()) {
    group.sort((a, b) => Number(mine(b)) - Number(mine(a)) || b.count - a.count);
    if (group.length > FLOWS) group.length = FLOWS;
  }
  ordered.set(layout, { box, depths });
  return depths;
}

export function draw(ctx: CanvasRenderingContext2D, scene: Scene): void {
  const frame = new Frame(ctx, scene);
  ctx.save();
  try {
    frame.draw();
  } finally {
    ctx.restore();
  }
}

/** Visibility and selection are fixed for one paint, including the final label pass. */
class Frame {
  private readonly boxes: Map<number, Box[]>;
  private readonly cells: Cell[] = [];
  private readonly near: ReadonlySet<File> | null;
  private readonly overlay: boolean;

  constructor(
    private readonly ctx: CanvasRenderingContext2D,
    private readonly scene: Scene,
  ) {
    const { layout, box, file, scale } = scene;
    this.near = box && !file ? beside(layout, box) : null;
    this.overlay = TITLE * scale < 13;
    const { a, d, e, f } = ctx.getTransform();
    const left = -e / a - 16 / scale,
      right = (ctx.canvas.width - e) / a + 16 / scale;
    const top = -f / d - 16 / scale,
      bottom = (ctx.canvas.height - f) / d + 16 / scale;
    const visible = ({ x, y, w, h }: Rect) =>
      x + w >= left && x <= right && y + h >= top && y <= bottom;

    this.boxes = Map.groupBy(layout.boxes.filter(visible), (box) => box.depth);
    for (const cell of layout.cells.values()) if (visible(cell)) this.cells.push(cell);
  }

  draw() {
    const { boxes } = this;
    const { layout, box, file } = this.scene;
    const groups = flows(layout, box);
    const depths = new Set([...boxes.keys(), ...groups.keys()]);
    for (const depth of [...depths].sort((a, b) => a - b)) {
      this.arrows(groups.get(depth) ?? []);
      this.drawBoxes(boxes.get(depth) ?? []);
    }

    this.drawCells();
    if (file) this.ties(file);
    this.names();
  }

  private drawBoxes(row: Box[]) {
    const { ctx, near } = this;
    const { theme, box, file, scale } = this.scene;
    ctx.fillStyle = paint(theme.surface);
    for (const b of row) ctx.fillRect(b.x, b.y, b.w, b.h);
    for (const b of row) {
      const hue = b.layer === null ? theme.edge : (theme.layers.get(b.layer) ?? theme.edge);
      const faint = file !== null || (near && !b.files.some((item) => near.has(item)));
      ctx.strokeStyle = paint(hue, faint ? 60 : 255);
      ctx.lineWidth = (b === box && !file ? 3 : 1.3) / scale;
      ctx.strokeRect(b.x, b.y, b.w, b.h);
    }
  }

  private arrows(group: Flow[]) {
    const { ctx } = this;
    const { layout, theme, box, file, scale } = this.scene;
    const color = (flow: Flow) => {
      if (file) return paint(theme.edge, 40);
      if (flow.from === box) return paint(theme.ink);
      if (flow.to === box) return paint(theme.focus);
      if (layout.up.has(flow)) return paint(theme.critical, box ? 60 : 255);
      return paint(theme.edge, box ? 40 : 190);
    };
    const heads = [];
    for (const flow of group) {
      let shape = paths.get(flow);
      if (!shape) {
        shape = curve(flow);
        paths.set(flow, shape);
      }
      const hue = color(flow);
      ctx.strokeStyle = hue;
      ctx.lineWidth = Math.max(shape.wide, 0.6 / scale);
      ctx.stroke(shape.path);
      heads.push({ head: shape.head, hue });
    }
    for (const { head, hue } of heads) {
      ctx.fillStyle = hue;
      ctx.fill(head);
    }
  }

  private drawCells() {
    const { ctx, cells, near } = this;
    const { theme, wrong, file, scale } = this.scene;
    const shown = file
      ? new Set([file, ...file.uses.map((t) => t.file), ...file.usedBy.map((t) => t.file)])
      : near;
    const bad = [];
    for (const cell of cells) {
      const hue = theme.layers.get(cell.file.layer) ?? theme.soft;
      ctx.fillStyle = paint(hue, !shown || shown.has(cell.file) ? 70 : 16);
      ctx.fillRect(cell.x, cell.y, cell.w, cell.h);
      if (wrong.has(cell.file.path)) bad.push(cell);
    }
    ctx.lineWidth = 1.8 / scale;
    for (const cell of bad) {
      ctx.strokeStyle = paint(theme.critical, !shown || shown.has(cell.file) ? 255 : 60);
      ctx.strokeRect(cell.x, cell.y, cell.w, cell.h);
    }
  }

  private ties(file: File) {
    const { ctx } = this;
    const { layout, theme, scale } = this.scene;
    const self = layout.cells.get(file);
    if (!self) return;
    const lines = (ties: Tie[], color: Color) => {
      ctx.beginPath();
      for (const tie of ties) {
        if (!tie.sure) continue;
        const cell = layout.cells.get(tie.file);
        if (!cell) continue;
        ctx.moveTo(self.x + self.w / 2, self.y + self.h / 2);
        ctx.lineTo(cell.x + cell.w / 2, cell.y + cell.h / 2);
      }
      ctx.strokeStyle = paint(color);
      ctx.stroke();
    };
    ctx.lineWidth = 1.5 / scale;
    lines(file.usedBy, theme.focus);
    lines(file.uses, theme.ink);
    ctx.lineWidth = 3 / scale;
    ctx.strokeRect(self.x, self.y, self.w, self.h);
  }

  private fitTitle(box: Box, full: number) {
    const { ctx } = this;
    const { scale } = this.scene;
    const room = box.w * scale - (this.overlay ? 8 : 10 * scale);
    if (room <= 0) return null;
    let text = box.name;
    let width = ctx.measureText(text).width;
    if (width > room) {
      text = text.slice(text.lastIndexOf('/') + 1);
      width = ctx.measureText(text).width;
    }
    if (!width) return null;
    const size = Math.min(full, (full * room) / width);
    if (size < SMALLEST) return null;
    return { width, room, text, size };
  }

  private names() {
    const { ctx, boxes, cells, overlay } = this;
    const { theme, scale } = this.scene;
    // Work in CSS pixels for type and padding, retaining the device pixel ratio.
    ctx.scale(1 / scale, 1 / scale);

    const rows = new Map<number, Rect[]>();
    const ink = paint(theme.ink);
    ctx.textBaseline = 'middle';
    ctx.textAlign = overlay ? 'center' : 'left';
    ctx.fillStyle = ink;
    for (const depth of [...boxes.keys()].sort((a, b) => a - b)) {
      const full = depth === 1 ? 13 : 11;
      const font = (size: number) => `${overlay ? 600 : 500} ${size}px ${fontFamily}`;
      ctx.font = font(full);

      const title = (box: Box) => {
        const label = this.fitTitle(box, full);
        if (!label) return;
        const { width, room, text, size } = label;
        const x = (box.x + (overlay ? box.w / 2 : 7)) * scale;
        const y = (box.y + (overlay ? (box.boxes.length ? 0 : box.h / 2) : TITLE / 2 + 2)) * scale;
        if (overlay) {
          const w = Math.min(width, room) + 8,
            h = size + 4;
          if (!reserve(rows, { x: x - w / 2, y: y - h / 2, w, h })) return;
          ctx.fillStyle = paint(theme.surface, 225);
          ctx.fillRect(x - w / 2, y - h / 2, w, h);
          ctx.fillStyle = ink;
        }
        if (size < full) ctx.font = font(size);
        ctx.fillText(text, x, y, room);
        if (size < full) ctx.font = font(full);
      };
      for (const box of boxes.get(depth) ?? []) title(box);
    }
    if (!overlay) fileNames(ctx, cells, scale);
  }
}

// At small scales a parent's name can cover a child's. Give outer boxes first choice.
function reserve(rows: Map<number, Rect[]>, rect: Rect) {
  const { x, y, w, h } = rect;
  const first = Math.floor(y / 20),
    last = Math.floor((y + h) / 20);
  for (let i = first; i <= last; i++) {
    if (rows.get(i)?.some((r) => r.x < x + w && r.x + r.w > x && r.y < y + h && r.y + r.h > y))
      return false;
  }
  for (let i = first; i <= last; i++) {
    const row = rows.get(i) ?? [];
    row.push(rect);
    rows.set(i, row);
  }
  return true;
}

function fileNames(ctx: CanvasRenderingContext2D, cells: Cell[], scale: number) {
  ctx.font = `500 11px ${fontFamily}`;
  let count = 0;
  for (const { file, x, y, w, h } of cells) {
    const room = (w - 8) * scale;
    if (h * scale < 14 || room <= 0) continue;
    const name = file.path.slice(file.path.lastIndexOf('/') + 1);
    const text = ctx.measureText(name).width <= room ? name : name.split('.')[0];
    if (!text || ctx.measureText(text).width > room) continue;
    ctx.fillText(text, (x + 4) * scale, y * scale + Math.min(4 * scale + 6, (h * scale) / 2));
    if (++count === NAMES) break;
  }
}
