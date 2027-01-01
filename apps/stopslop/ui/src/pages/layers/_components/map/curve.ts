// Connect facing edges. Bias the endpoints toward each other and separate
// opposite directions so both arrowheads are visible on a two-way dependency.
import type { Rect } from './layout';

const middle = (start: number, size: number) => start + size / 2;

function point(start: number, size: number, other: number, offset: number) {
  const mid = middle(start, size);
  const lean = (other - mid) * 0.3 + offset;
  return mid + Math.max(-size * 0.38, Math.min(size * 0.38, lean));
}

// Consecutive cells share a boundary. Move the endpoint a few pixels inside
// each tile to leave space for an arrow even when the gap is zero.
function reach(rect: Rect, across: boolean, scale: number) {
  const size = across ? rect.w : rect.h;
  const inset = 'file' in rect ? Math.min(9 / scale, size * 0.3) : 0;
  return size / 2 - inset;
}

export function curve(a: Rect, b: Rect, scale: number) {
  const ax = middle(a.x, a.w);
  const ay = middle(a.y, a.h);
  const bx = middle(b.x, b.w);
  const by = middle(b.y, b.h);
  const across = Math.abs(ax - bx) - (a.w + b.w) / 2 > Math.abs(ay - by) - (a.h + b.h) / 2;
  const direction = Math.sign(across ? bx - ax : by - ay);
  const offset = (direction * 4) / scale;
  const x = across ? ax + direction * reach(a, across, scale) : point(a.x, a.w, bx, offset);
  const y = across ? point(a.y, a.h, by, offset) : ay + direction * reach(a, across, scale);
  const endX = across ? bx - direction * reach(b, across, scale) : point(b.x, b.w, ax, offset);
  const endY = across ? point(b.y, b.h, ay, offset) : by - direction * reach(b, across, scale);
  const gap = Math.abs(across ? endX - x : endY - y);
  const length = Math.min(7 / scale, gap * 0.45);
  const dx = across ? length * direction : 0;
  const dy = across ? 0 : length * direction;
  const bendX = across ? (endX - x - dx) / 2 : 0;
  const bendY = across ? 0 : (endY - y - dy) / 2;
  const path = new Path2D();
  path.moveTo(x, y);
  path.bezierCurveTo(
    x + bendX,
    y + bendY,
    endX - dx - bendX,
    endY - dy - bendY,
    endX - dx,
    endY - dy,
  );
  const head = new Path2D();
  head.moveTo(endX, endY);
  head.lineTo(endX - dx - dy * 0.65, endY - dy - dx * 0.65);
  head.lineTo(endX - dx + dy * 0.65, endY - dy + dx * 0.65);
  head.closePath();
  // The control points stay between the endpoints. The viewport includes the arrowhead margin.
  return {
    path,
    head,
    x: Math.min(x, endX),
    y: Math.min(y, endY),
    w: Math.abs(endX - x),
    h: Math.abs(endY - y),
  };
}
