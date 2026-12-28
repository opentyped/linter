import { zoomIdentity, type ZoomTransform } from 'd3-zoom';

import type { Picked } from './draw';
import type { Layout, Rect } from './layout';

export function fit(root: Rect, width: number, height: number) {
  const available = (size: number) => Math.max(1, size - 40);
  const scale = Math.min(
    2,
    available(width) / Math.max(1, root.w),
    available(height) / Math.max(1, root.h),
  );
  return zoomIdentity
    .translate(width / 2, height / 2)
    .scale(scale)
    .translate(-root.x - root.w / 2, -root.y - root.h / 2);
}

// Descend only through the boxes under the pointer. Siblings never overlap.
export function pick(layout: Layout, view: ZoomTransform, point: [number, number]): Picked {
  const [x, y] = view.invert(point);
  const contains = (r: Rect) => x >= r.x && x < r.x + r.w && y >= r.y && y < r.y + r.h;
  let box = layout.root;
  let child = box.boxes.find(contains);
  while (child) {
    box = child;
    child = box.boxes.find(contains);
  }
  const file = box.own.find((file) => {
    const cell = layout.cells.get(file);
    return cell && contains(cell);
  });
  return { file: file ?? null, box: box === layout.root ? null : box };
}
