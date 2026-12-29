import { select } from 'd3-selection';
import { zoom, zoomIdentity, type ZoomTransform } from 'd3-zoom';

import type { Picked } from './draw';
import type { Layout, Rect } from './layout';

export function fit(root: Rect, width: number, height: number) {
  const available = (size: number) => Math.max(1, size - 40);
  const scale = Math.min(
    2,
    available(width) / Math.max(1, root.w),
    available(height) / Math.max(1, root.h),
  );
  return centered(root, width, height, scale);
}

function centered(rect: Rect, width: number, height: number, scale: number) {
  return zoomIdentity
    .translate(width / 2, height / 2)
    .scale(scale)
    .translate(-rect.x - rect.w / 2, -rect.y - rect.h / 2);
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

export function target(layout: Layout, { file, box }: Picked) {
  return file ? layout.cells.get(file) : (box ?? undefined);
}

export function navigate(canvas: HTMLCanvasElement, repaint: () => void) {
  const surface = select(canvas);
  const pan = zoom<HTMLCanvasElement, unknown>()
    .scaleExtent([0.25, 32])
    .clickDistance(3)
    .on('zoom', repaint);
  surface.call(pan).on('dblclick.zoom', null);

  function show(root: Rect, selected?: Rect, detail = false) {
    const { clientWidth: w, clientHeight: h } = canvas;
    const full = fit(root, w, h);
    if (!selected) {
      pan.transform(surface, full);
      return;
    }
    // Keep neighbours in frame. Enlarge a tiny selection enough to locate it on arrival.
    const { w: width, h: height } = selected;
    const zoom = detail ? 32 : Math.max(60 / width, 34 / height);
    const scale = Math.min(32, zoom, (w * 0.8) / width, (h * 0.8) / height);
    if (scale <= full.k) {
      pan.transform(surface, full);
      return;
    }
    // Clamp a corner selection to the map edges.
    const view = centered(selected, w, h, scale);
    const x = Math.min(20, Math.max(w - 20 - root.w * scale, view.x));
    const y = Math.min(20, Math.max(h - 20 - root.h * scale, view.y));
    pan.transform(surface, zoomIdentity.translate(x, y).scale(scale));
  }

  return {
    show,
    zoom: (factor: number) => {
      pan.scaleBy(surface, factor);
    },
    move: (x: number, y: number) => {
      pan.translateBy(surface, x, y);
    },
    detach() {
      surface.on('.zoom', null);
      pan.on('zoom', null);
    },
  };
}

export type Controls = ReturnType<typeof navigate>;
