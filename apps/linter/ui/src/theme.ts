// The page's colors, as the map needs them: the style sheet has them once.

import type { Repo } from "./repo/read";

export type Color = [number, number, number];

const HUES = 7;

export type Theme = {
  plane: Color;
  surface: Color;
  line: Color;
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
    plane: color("--plane"),
    surface: color("--surface"),
    line: color("--line"),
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
