import { css } from "@emotion/react";

import type { Repo } from "./api";

// The canvas samples the same CSS variables as the rest of the page.
export const globals = css`
  :root {
    color-scheme: light dark;
    --plane: light-dark(#f6f8fb, #101319);
    --ink: light-dark(#1b283f, #e3eaf6);
    --surface: light-dark(white, #191e26);
    --soft: light-dark(#57667e, #a2afc2);
    --line: light-dark(#dfe5ee, #323946);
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
    font:
      13px/1.45 system-ui,
      sans-serif;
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
    used.map((layer) => [layer, `--layer-${largest.has(layer) ? next++ : "other"}`] as const),
  );
}

/** The page's colors, and those of `hues`, the name of each layer's color. */
export function theme(hues: Map<string, string>): Theme {
  const pen = new OffscreenCanvas(1, 1).getContext("2d", { willReadFrequently: true });
  if (!pen) throw new Error("this browser draws on no canvas");
  const probe = document.body.appendChild(document.createElement("i"));
  const color = (name: string): Color => {
    probe.style.color = paint(name);
    pen.fillStyle = getComputedStyle(probe).color;
    pen.fillRect(0, 0, 1, 1);
    const [r = 0, g = 0, b = 0] = pen.getImageData(0, 0, 1, 1).data;
    return [r, g, b];
  };
  const theme = {
    surface: color("--surface"),
    edge: color("--edge"),
    ink: color("--ink"),
    soft: color("--soft"),
    focus: color("--focus"),
    critical: color("--critical"),
    layers: new Map([...hues].map(([layer, name]) => [layer, color(name)])),
  };
  probe.remove();
  return theme;
}
