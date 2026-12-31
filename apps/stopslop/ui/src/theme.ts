import { css } from '@emotion/react';

import type { Repo } from './api';

export function typography(platform: string) {
  if (platform.startsWith('Mac')) {
    return {
      ui: '-apple-system, BlinkMacSystemFont, sans-serif',
      inline: "'SF Mono', Monaco, Menlo, Courier, monospace",
      editor: "Menlo, Monaco, 'Courier New', monospace",
      size: 12,
    };
  }
  if (platform.startsWith('Win')) {
    return {
      ui: 'Segoe WPC, Segoe UI, sans-serif',
      inline: "Consolas, 'Courier New', monospace",
      editor: "Consolas, 'Courier New', monospace",
      size: 14,
    };
  }
  return {
    ui: 'system-ui, Ubuntu, Droid Sans, sans-serif',
    inline: "'Ubuntu Mono', 'Liberation Mono', 'DejaVu Sans Mono', 'Courier New', monospace",
    editor: 'Droid Sans Mono, monospace',
    size: 14,
  };
}

const fonts = typography(navigator.platform);

export const fontFamily = fonts.ui;

export const nativeField = css`
  min-width: 0;
  min-height: 30px;
  padding: 4px 10px;
  border: 1px solid var(--control-border);
  border-radius: 6px;
  box-shadow: var(--control-shadow);
  background-color: var(--surface);
  color: var(--ink);
  font: 400 13px/1.45 ${fontFamily};
  transition: border-color 120ms;
  &::placeholder {
    color: var(--soft);
    opacity: 1;
  }
  &:enabled:hover {
    border-color: var(--control-hover-border);
  }
  &:focus {
    outline: 2px solid var(--focus);
    outline-offset: 1px;
  }
  &:disabled {
    background-color: var(--control-hover);
    border-color: var(--line);
    color: var(--soft);
    box-shadow: none;
    cursor: default;
  }
`;

// The canvas samples the same CSS variables as the rest of the page.
export const globals = css`
  :root {
    --mono: ${fonts.inline};
    --editor: ${fonts.editor};
    --editor-size: ${fonts.size}px;
    color-scheme: light dark;
    --library-width: clamp(235px, 21vw, 285px);
    --plane: light-dark(#fafafa, #101011);
    --ink: light-dark(#18181b, #f4f4f5);
    --surface: light-dark(white, #18181a);
    --soft: light-dark(#626266, #a8a8ad);
    --line: light-dark(#e6e6e8, #333336);
    --control-border: light-dark(#d6d6d9, #434347);
    --control-hover-border: light-dark(#a1a1a6, #717178);
    --control-hover: light-dark(#f4f4f5, #27272a);
    --control-shadow: 0 1px 2px light-dark(#0000000a, #00000029);
    --button-bg: light-dark(#171717, #fafafa);
    --button-hover: light-dark(#363636, #dedede);
    --button-ink: light-dark(white, #101010);
    --menu-shadow: 0 4px 16px light-dark(#00000012, #00000040), var(--control-shadow);
    --accent: light-dark(#245ec7, #91baff);
    --selected: light-dark(#eaf1ff, #203456);
    --edge: light-dark(#c2c2c2, #474747);
    --focus: light-dark(#257de0, #338ced);
    --critical: #dc3c3d;
    --layer-0: light-dark(#257de0, #338ced);
    --layer-1: light-dark(#f47230, #e76624);
    --layer-2: light-dark(#00b894, #00a888);
    --layer-3: light-dark(#f2a600, #d28e05);
    --layer-4: light-dark(#ee7fac, #e24d8b);
    --layer-5: light-dark(#008a17, #0aac23);
    --layer-6: light-dark(#6a4ce2, #9887ef);
    --layer-other: light-dark(#9a9a9a, #777777);
  }
  * {
    box-sizing: border-box;
    margin: 0;
  }
  body {
    background: var(--plane);
    color: var(--ink);
    font: 13px/1.45 ${fontFamily};
  }
  button,
  input,
  select,
  textarea {
    font-family: ${fontFamily};
  }
  :where(input:not([type]), input:is([type='search'], [type='number']):not(.MuiInputBase-input)) {
    ${nativeField}
  }
  select:not([multiple], [size]):not(.MuiNativeSelect-select) {
    ${nativeField}
    appearance: none;
    padding-right: 30px;
    background-image: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 16 16'%3E%3Cpath d='m4 6 4 4 4-4' fill='none' stroke='%237d7d82' stroke-width='1.6' stroke-linecap='round' stroke-linejoin='round'/%3E%3C/svg%3E");
    background-repeat: no-repeat;
    background-position: right 7px center;
    background-size: 16px;
    cursor: pointer;
    @media (forced-colors: active) {
      appearance: auto;
      background-image: none;
      padding-right: 6px;
    }
  }
  select:not([multiple]):not([size]) {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  @media (pointer: fine) and (forced-colors: none) {
    @supports (appearance: base-select) {
      select:not([multiple]):not([size]),
      select::picker(select) {
        appearance: base-select;
      }
      select::picker-icon {
        display: none;
      }
      select::picker(select) {
        margin-block: 4px;
        padding: 4px;
        border: 1px solid var(--control-border);
        border-radius: 8px;
        box-shadow: var(--menu-shadow);
        background: var(--surface);
        color: var(--ink);
        max-width: min(90vw, 36rem);
        max-height: 45vh;
        overflow: auto;
      }
      select option {
        padding: 6px 9px;
        border-radius: 4px;
        overflow-wrap: anywhere;
        white-space: normal;
      }
      select option:enabled:hover,
      select option:checked {
        background: var(--control-hover);
      }
      select option:focus-visible {
        outline: 2px solid var(--focus);
        outline-offset: -2px;
      }
    }
  }
  code,
  kbd,
  samp {
    font-family: var(--mono);
  }
  pre {
    font-family: var(--editor);
    font-size: var(--editor-size);
  }
  pre code {
    font: inherit;
  }
`;

export type Color = [number, number, number];

const HUES = 7;

export type Theme = {
  surface: Color;
  edge: Color;
  ink: Color;
  soft: Color;
  focus: Color;
  critical: Color;
  layers: Map<string, Color>;
};

/** How a style names one of the page's colors. */
export const paint = (name: string) => `var(${name})`;

/** The name of each layer's color: hues for those with the most files, gray for the rest. */
export function hues(repo: Repo): Map<string, string> {
  const sizes = new Map<string, number>();
  for (const { layer, test } of repo.files) {
    if (!test) sizes.set(layer, (sizes.get(layer) ?? 0) + 1);
  }
  const used = repo.layers.filter((layer) => sizes.has(layer));
  const size = (layer: string) => sizes.get(layer) ?? 0;
  const largest = new Set(used.toSorted((a, b) => size(b) - size(a)).slice(0, HUES));
  let next = 0;
  return new Map(
    used.map((layer) => [layer, `--layer-${largest.has(layer) ? next++ : 'other'}`] as const),
  );
}

/** The page's colors, and those of `hues`, the name of each layer's color. */
export function theme(hues: Map<string, string>): Theme {
  const pen = new OffscreenCanvas(1, 1).getContext('2d', { willReadFrequently: true });
  if (!pen) throw new Error('this browser draws on no canvas');
  const probe = document.body.appendChild(document.createElement('i'));
  const color = (name: string): Color => {
    probe.style.color = paint(name);
    pen.fillStyle = getComputedStyle(probe).color;
    pen.fillRect(0, 0, 1, 1);
    const [r = 0, g = 0, b = 0] = pen.getImageData(0, 0, 1, 1).data;
    return [r, g, b];
  };
  const theme = {
    surface: color('--surface'),
    edge: color('--edge'),
    ink: color('--ink'),
    soft: color('--soft'),
    focus: color('--focus'),
    critical: color('--critical'),
    layers: new Map([...hues].map(([layer, name]) => [layer, color(name)])),
  };
  probe.remove();
  return theme;
}
