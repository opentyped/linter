import { select } from 'd3-selection';
import { zoom, zoomTransform } from 'd3-zoom';
import { useEffectEvent, useLayoutEffect, useRef, useState } from 'react';

import type { Theme } from '@/theme';

import { draw, type Picked, type Scene } from './draw';
import type { Layout, Rect } from './layout';
import { fit, pick } from './view';

type Props = {
  layout: Layout;
  theme: Theme;
  wrong: ReadonlySet<string>;
  picked: Picked;
  onPick: (picked: Picked) => void;
};

function paint(canvas: HTMLCanvasElement, scene: Omit<Scene, 'scale'>) {
  const ctx = canvas.getContext('2d');
  if (!ctx) return;
  const { x, y, k } = zoomTransform(canvas);
  const ratio = window.devicePixelRatio || 1;
  ctx.resetTransform();
  ctx.clearRect(0, 0, canvas.width, canvas.height);
  ctx.setTransform(ratio * k, 0, 0, ratio * k, ratio * x, ratio * y);
  draw(ctx, { ...scene, scale: k });
}

function navigate(canvas: HTMLCanvasElement, root: Rect, repaint: () => void) {
  const surface = select(canvas);
  const pan = zoom<HTMLCanvasElement, unknown>()
    .scaleExtent([2 ** -12, 32])
    .clickDistance(3)
    .on('zoom', repaint);
  surface.call(pan).on('dblclick.zoom', null);
  const resize = () => {
    const { clientWidth: width, clientHeight: height } = canvas;
    const ratio = window.devicePixelRatio || 1;
    canvas.width = Math.round(width * ratio);
    canvas.height = Math.round(height * ratio);
    pan.transform(surface, fit(root, width, height));
  };
  const observer = new ResizeObserver(resize);
  observer.observe(canvas);
  return () => {
    observer.disconnect();
    surface.on('.zoom', null);
    pan.on('zoom', null);
  };
}

export function Canvas({ layout, theme, wrong, picked, onPick }: Props) {
  const ref = useRef<HTMLCanvasElement>(null);
  const [over, hover] = useState<(Picked & { x: number; y: number; below: boolean }) | null>(null);
  const file = picked.file;
  const box = file ? null : (picked.box ?? over?.box ?? null);
  const repaint = useEffectEvent(() => {
    if (ref.current) paint(ref.current, { layout, theme, wrong, file, box });
  });
  useLayoutEffect(() => {
    const canvas = ref.current;
    if (!canvas) return;
    let frame = 0;
    const detach = navigate(canvas, layout.root, () => {
      hover(null);
      cancelAnimationFrame(frame);
      frame = requestAnimationFrame(() => {
        repaint();
      });
    });
    return () => {
      detach();
      cancelAnimationFrame(frame);
    };
  }, [layout]);
  useLayoutEffect(() => {
    repaint();
  }, [layout, theme, wrong, file, box]);

  return (
    <div className="map">
      <canvas
        ref={ref}
        aria-label="Dependency map"
        className={over ? 'over' : undefined}
        onPointerLeave={() => {
          hover(null);
        }}
        onPointerMove={({ currentTarget, nativeEvent: { offsetX: x, offsetY: y, buttons } }) => {
          if (buttons) return;
          const hit = pick(layout, zoomTransform(currentTarget), [x, y]);
          hover(hit.box ? { ...hit, x, y, below: y < currentTarget.clientHeight / 2 } : null);
        }}
        onClick={({ currentTarget, nativeEvent: { offsetX, offsetY } }) => {
          const hit = pick(layout, zoomTransform(currentTarget), [offsetX, offsetY]);
          onPick({ file: hit.file, box: hit.file ? null : hit.box });
        }}
      />
      {over && (
        <div
          className="tip"
          style={{
            left: `clamp(0px, ${over.x + 10}px, 100% - 420px)`,
            top: over.y,
            transform: over.below ? 'translateY(12px)' : 'translateY(calc(-100% - 12px))',
          }}
        >
          {tip(over)}
        </div>
      )}
    </div>
  );
}

function tip({ file, box }: Picked) {
  return file
    ? `${file.path}\n${file.lines.toLocaleString()} lines, uses ${file.uses.length}, used by ${file.usedBy.length}`
    : `${box?.name ?? ''}\n${box?.files.length ?? 0} files`;
}
