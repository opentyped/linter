import styled from '@emotion/styled';
import Add from '@mui/icons-material/Add';
import Fit from '@mui/icons-material/FitScreenRounded';
import Remove from '@mui/icons-material/Remove';
import { IconButton } from '@mui/material';
import {
  type KeyboardEvent,
  type ReactNode,
  useLayoutEffect,
  useMemo,
  useReducer,
  useRef,
  useState,
} from 'react';

import { maxScale, viewport } from './viewport';

type Size = { width: number; height: number };
type Drawing = Size & { content: ReactNode; padding?: number };
type Props = {
  label: string;
  controls?: ReactNode;
  selected?: string;
  children: (width: number, height: number) => Drawing;
};

type Viewport = ReturnType<typeof viewport>;

function resize(previous: Size, next: Size) {
  return previous.width === next.width && previous.height === next.height ? previous : next;
}

function useDiagram(children: Props['children'], selected?: string) {
  const pane = useRef<HTMLDivElement>(null);
  const [{ width, height }, measure] = useReducer(resize, { width: 0, height: 0 });
  const layer = useRef<HTMLDivElement>(null);
  const view = useRef<Viewport | null>(null);
  const [scale, setScale] = useState(1);
  const drawing = useMemo(
    () => (width && height ? children(width, height) : { width: 0, height: 0, content: null }),
    [children, width, height],
  );
  const fit = Math.min(
    1.15,
    width / Math.max(1, drawing.width),
    Math.max(0, height - 2 * (drawing.padding ?? 0)) / Math.max(1, drawing.height),
  );
  const minimum = Math.min(0.1, fit / 2);

  useLayoutEffect(() => {
    const node = pane.current;
    if (!node || !layer.current) return;
    const controls = viewport(node, layer.current, setScale);
    view.current = controls;
    const observer = new ResizeObserver(() => {
      measure({ width: node.clientWidth, height: node.clientHeight });
    });
    observer.observe(node);
    return () => {
      observer.disconnect();
      controls.detach();
      view.current = null;
    };
  }, []);

  useLayoutEffect(() => {
    if (fit) view.current?.resize({ width: drawing.width, height: drawing.height }, minimum, fit);
  }, [fit, minimum, width, height, drawing.width, drawing.height]);

  useLayoutEffect(() => {
    if (selected) view.current?.reveal();
  }, [selected, width, height]);

  return { pane, layer, view, drawing, scale, minimum };
}

const panKeys: Record<string, [number, number]> = {
  ArrowLeft: [80, 0],
  ArrowRight: [-80, 0],
  ArrowUp: [0, 80],
  ArrowDown: [0, -80],
};

function keyboard(event: KeyboardEvent, view: Viewport | null) {
  if (!view || event.ctrlKey || event.altKey || event.metaKey) return;
  const direction = panKeys[event.key];
  if (direction) view.move(...direction);
  else if (event.key === '+' || event.key === '=') view.scale(1.25);
  else if (event.key === '-') view.scale(0.8);
  else if (event.key === '0') view.fit();
  else return;
  event.preventDefault();
}

export function Canvas({ label, controls, selected, children }: Props) {
  const { pane, layer, view, drawing, scale, minimum } = useDiagram(children, selected);
  return (
    <Surface aria-label={label}>
      <div
        className="pan"
        ref={pane}
        tabIndex={0}
        role="group"
        aria-label="Diagram"
        aria-description="Drag or use arrow keys to pan. Scroll, pinch or press plus and minus to zoom. Press 0 to fit."
        onFocus={(event) => {
          if (event.target !== event.currentTarget && event.target.matches(':focus-visible'))
            if (selected) view.current?.reveal(event.target);
        }}
        onKeyDown={(event) => {
          keyboard(event, view.current);
        }}
      >
        <div
          ref={layer}
          className="drawing"
          style={{ width: drawing.width, height: drawing.height }}
        >
          {drawing.content}
        </div>
      </div>
      <footer>
        {controls}
        <div role="group" aria-label="Diagram controls">
          <IconButton
            title="Zoom out"
            disabled={scale <= minimum}
            onClick={() => {
              view.current?.scale(0.8);
            }}
          >
            <Remove />
          </IconButton>
          <span>{Math.round(scale * 100)}%</span>
          <IconButton
            title="Zoom in"
            disabled={scale >= maxScale}
            onClick={() => {
              view.current?.scale(1.25);
            }}
          >
            <Add />
          </IconButton>
          <IconButton
            title="Fit to view"
            onClick={() => {
              view.current?.fit();
            }}
          >
            <Fit />
          </IconButton>
        </div>
      </footer>
    </Surface>
  );
}

const Surface = styled.section`
  display: grid;
  min-width: 0;
  min-height: 0;
  height: 100%;
  grid-template-rows: minmax(0, 1fr) auto;
  grid-template-columns: minmax(0, 1fr);
  background: radial-gradient(
      circle,
      color-mix(in srgb, var(--soft) 17%, transparent) 0.8px,
      transparent 1px
    )
    center / 18px 18px;
  .pan {
    position: relative;
    overflow: clip;
    touch-action: none;
    user-select: none;
    cursor: grab;
    &:active,
    &:active * {
      cursor: grabbing;
    }
    &:focus-visible {
      outline: 2px solid var(--focus);
      outline-offset: -2px;
    }
  }
  .drawing {
    position: absolute;
    transform-origin: top left;
  }
  footer,
  footer > :not(select) {
    display: flex;
    align-items: center;
    gap: 5px;
  }
  footer {
    flex-wrap: wrap;
    padding: 3px 10px 9px;
    color: var(--soft);
    font-size: 12px;
    font-variant-numeric: tabular-nums;
    > :not(select) {
      min-width: 0;
      background: var(--surface);
      border: 1px solid var(--line);
      border-radius: 8px;
      padding: 0 8px;
      height: 32px;
      color: inherit;
      font: inherit;
    }
    [role='group'] {
      margin-left: auto;
      padding-inline: 3px;
      gap: 1px;
      flex: none;
    }
    span {
      text-align: center;
      width: 38px;
    }
    button {
      padding: 5px;
    }
    svg {
      font-size: 17px;
    }
    input {
      accent-color: var(--accent);
      width: clamp(60px, 10vw, 130px);
      min-width: 0;
    }
    select {
      max-width: min(60%, 320px);
      text-overflow: ellipsis;
    }
    a {
      color: var(--accent);
      white-space: nowrap;
    }
    input,
    select {
      cursor: pointer;
    }
  }
`;
