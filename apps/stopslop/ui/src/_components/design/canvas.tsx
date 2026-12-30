import styled from '@emotion/styled';
import Add from '@mui/icons-material/Add';
import Fit from '@mui/icons-material/FitScreenRounded';
import Remove from '@mui/icons-material/Remove';
import { IconButton } from '@mui/material';
import { type ReactNode, useLayoutEffect, useRef, useState } from 'react';

type Drawing = { width: number; height: number; content: ReactNode };
type Props = {
  label: string;
  controls?: ReactNode;
  selected?: string;
  children: (width: number, height: number) => Drawing;
};

export function Canvas({ label, controls, selected, children }: Props) {
  const pane = useRef<HTMLDivElement>(null);
  const [{ width, height }, measure] = useState({ width: 0, height: 0 });
  const [zoom, setZoom] = useState<number>();
  const drawing = children(width, height);
  const fit = Math.min(1.15, width / drawing.width, height / drawing.height);
  const scale = zoom ?? fit;

  useLayoutEffect(() => {
    const node = pane.current;
    if (!node) return;
    const observer = new ResizeObserver(() => {
      measure({ width: node.clientWidth, height: node.clientHeight });
    });
    observer.observe(node);
    return () => {
      observer.disconnect();
    };
  }, []);

  useLayoutEffect(() => {
    const node = pane.current;
    if (!node || !zoom) return;
    const target = node.querySelector('.drawing [aria-current]') ?? node.firstElementChild;
    if (!target) return;
    const box = target.getBoundingClientRect();
    const area = node.getBoundingClientRect();
    node.scrollLeft += box.left - area.left + (box.width - width) / 2;
    node.scrollTop += box.top - area.top + (box.height - height) / 2;
  }, [selected, zoom, width, height]);

  return (
    <Surface aria-label={label}>
      <div className="pan" ref={pane}>
        <div style={{ width: drawing.width * scale, height: drawing.height * scale }}>
          <div
            className="drawing"
            style={{ width: drawing.width, height: drawing.height, transform: `scale(${scale})` }}
          >
            {drawing.content}
          </div>
        </div>
      </div>
      <footer>
        {controls}
        <div role="group" aria-label="Diagram controls">
          <IconButton
            title="Zoom out"
            disabled={scale <= fit}
            onClick={() => {
              setZoom(Math.max(fit, scale / 1.25));
            }}
          >
            <Remove />
          </IconButton>
          <span>{Math.round(scale * 100)}%</span>
          <IconButton
            title="Zoom in"
            disabled={scale >= 2}
            onClick={() => {
              setZoom(Math.min(2, scale * 1.25));
            }}
          >
            <Add />
          </IconButton>
          <IconButton
            title="Fit to view"
            onClick={() => {
              setZoom(undefined);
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
    display: flex;
    overflow: auto;
    scrollbar-width: thin;
    overscroll-behavior: contain;
  }
  .pan > div {
    position: relative;
    margin: auto;
    flex: none;
    overflow: clip;
  }
  .drawing {
    position: absolute;
    transform-origin: top left;
  }
  footer,
  footer > * {
    display: flex;
    align-items: center;
    gap: 5px;
  }
  footer {
    padding: 3px 10px 9px;
    color: var(--soft);
    font-size: 12px;
    font-variant-numeric: tabular-nums;
    > * {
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
      max-width: min(45%, 220px);
    }
    input,
    select {
      cursor: pointer;
    }
  }
`;
