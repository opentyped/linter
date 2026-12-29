import styled from '@emotion/styled';
import { zoomTransform } from 'd3-zoom';
import {
  type KeyboardEvent,
  type ReactNode,
  useEffectEvent,
  useLayoutEffect,
  useRef,
  useState,
} from 'react';

import type { Theme } from '@/theme';

import { Controls } from './controls';
import { draw, type Picked, type Scene } from './draw';
import type { Layout, Size } from './layout';
import { type Controls as Navigation, navigate, pick, target } from './view';

const Stage = styled.div`
  display: grid;
  grid-template-rows: minmax(0, 1fr) auto;
  min-width: 0;
  min-height: 0;
  container-type: inline-size;
  .map {
    position: relative;
    min-height: 0;
    overflow: hidden;
  }
  canvas {
    display: block;
    width: 100%;
    height: 100%;
    touch-action: none;
    cursor: grab;
    &.over {
      cursor: pointer;
    }
    &:active {
      cursor: grabbing;
    }
  }
  .tip {
    position: absolute;
    pointer-events: none;
    width: max-content;
    max-width: min(390px, 100%);
    overflow-wrap: anywhere;
    padding: 8px 11px;
    border: 1px solid var(--line);
    border-radius: 6px;
    background: var(--surface);
    box-shadow: 0 3px 14px color-mix(in srgb, var(--ink) 12%, transparent);
    font-size: 12px;
    p {
      color: var(--soft);
    }
  }
  .empty {
    display: grid;
    justify-items: center;
    align-content: center;
    text-align: center;
    gap: 8px;
    padding: 16px;
    position: absolute;
    inset: 0;
    color: var(--soft);
  }
`;

type Props = {
  layout: Layout;
  theme: Theme;
  wrong: ReadonlySet<string>;
  picked: Picked;
  onPick: (picked: Picked) => void;
  onSize: (size: Size) => void;
  browsing: boolean;
  onBrowse: () => void;
  children: ReactNode;
};

type Hover = Picked & { x: number; y: number; below: boolean };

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

function useCanvas(props: Props) {
  const { layout, theme, wrong, picked, onSize } = props;
  const [over, hover] = useState<Hover | null>(null);
  const [percent, setPercent] = useState(100);
  const ref = useRef<HTMLCanvasElement>(null);
  const controls = useRef<Navigation>(null);
  const selected = target(layout, picked);
  const highlight = over && target(layout, over);
  const repaint = useEffectEvent(() => {
    const canvas = ref.current;
    if (!canvas) return;
    // Preview a group's references from its title. A pinned selection always wins.
    const preview = !picked.file && !picked.box && over && !over.file;
    const box = preview ? over.box : picked.box;
    paint(canvas, { layout, theme, wrong, file: picked.file, box, hover: highlight ?? undefined });
  });

  useLayoutEffect(() => {
    const canvas = ref.current;
    if (!canvas) return;
    let frame = 0;
    const nav = navigate(canvas, () => {
      hover(null);
      cancelAnimationFrame(frame);
      frame = requestAnimationFrame(() => {
        setPercent(Math.round(zoomTransform(canvas).k * 100));
        repaint();
      });
    });
    controls.current = nav;
    const resize = () => {
      const { clientWidth: w, clientHeight: h } = canvas;
      const ratio = window.devicePixelRatio || 1;
      canvas.width = Math.round(w * ratio);
      canvas.height = Math.round(h * ratio);
      if (w && h) onSize({ w, h });
    };
    const observer = new ResizeObserver(resize);
    observer.observe(canvas);
    resize();
    return () => {
      observer.disconnect();
      nav.detach();
      controls.current = null;
      cancelAnimationFrame(frame);
    };
  }, [onSize]);

  useLayoutEffect(() => {
    if (ref.current?.clientWidth) controls.current?.show(layout.root, selected);
  }, [layout, selected]);
  useLayoutEffect(() => {
    repaint();
  }, [layout, theme, wrong, picked.file, picked.box, highlight]);

  return { ref, over, hover, controls, selected, percent };
}

export function Canvas(props: Props) {
  const { layout, wrong, onPick, browsing, onBrowse, children } = props;
  const { ref, over, hover, controls, selected, percent } = useCanvas(props);
  const zoom = (factor: number) => controls.current?.zoom(factor);
  const fit = () => controls.current?.show(layout.root);
  const center = selected && (() => controls.current?.show(layout.root, selected, true));

  function keyboard(event: KeyboardEvent<HTMLCanvasElement>) {
    if (event.altKey || event.ctrlKey || event.metaKey) return;
    const step = 80 / zoomTransform(event.currentTarget).k;
    const keys: Record<string, () => void> = {
      '+': () => zoom(1.4),
      '=': () => zoom(1.4),
      '-': () => zoom(1 / 1.4),
      '0': fit,
      ArrowUp: () => controls.current?.move(0, step),
      ArrowDown: () => controls.current?.move(0, -step),
      ArrowLeft: () => controls.current?.move(step, 0),
      ArrowRight: () => controls.current?.move(-step, 0),
      Enter: onBrowse,
    };
    if (Object.hasOwn(keys, event.key)) {
      event.preventDefault();
      keys[event.key]?.();
    }
  }

  return (
    <Stage>
      <div className="map">
        <canvas
          ref={ref}
          aria-label="Dependency map"
          aria-description="Use arrow keys to pan, plus and minus to zoom, 0 to fit, or Enter to browse the map as a list."
          tabIndex={0}
          className={over ? 'over' : undefined}
          onKeyDown={keyboard}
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
            hover(null);
            onPick({ file: hit.file, box: hit.file ? null : hit.box });
          }}
        />
        {over && <Tip {...over} issue={!!over.file && wrong.has(over.file.path)} />}
        {!layout.cells.size && <div className="empty">{children}</div>}
      </div>
      <Controls {...{ onBrowse, browsing, zoom, fit, center, percent }} issues={!!wrong.size} />
    </Stage>
  );
}

function Tip({ file, box, x, y, below, issue }: Hover & { issue: boolean }) {
  const uses = file?.uses.filter((tie) => tie.sure).length;
  const usedBy = file?.usedBy.filter((tie) => tie.sure).length;
  return (
    <div
      className="tip"
      style={{
        left: `clamp(0px, ${x + 12}px, 100% - 390px)`,
        top: y,
        transform: below ? 'translateY(12px)' : 'translateY(calc(-100% - 12px))',
      }}
    >
      <strong>{file?.path ?? box?.name}</strong>
      <p>
        {file ? (
          <>
            {file.lines.toLocaleString()} lines · Uses {uses} · Used by {usedBy}
            {issue && ' · Has issues'}
          </>
        ) : (
          <>
            {box?.files.length.toLocaleString()} files{box?.layer && ' · ' + box.layer}
          </>
        )}
      </p>
    </div>
  );
}
