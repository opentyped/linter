// The way an arrow takes from one box to another: out of the bottom, into the top.

import type { Flow } from "../../model/box";

export type Point = [number, number];

const STEPS = 18;

export function curve({ from, to, count }: Flow): { path: Point[]; head: Point[]; wide: number } {
  const wide = Math.min(8, 1 + Math.sqrt(count) / 3);
  const down = to.y > from.y + from.h / 2;
  const beside = Math.abs(to.y - from.y) < Math.min(from.h, to.h) / 2;
  const [a, b] = beside ? sides(from, to) : ends(from, to, down);
  const [dx, dy] = beside ? [0, -30] : [0, (b[1] - a[1]) / 2];
  const long = 6 + wide * 1.5;
  const turn: Point = beside ? [0, 1] : [0, down ? 1 : -1];
  const tip: Point = [b[0] - turn[0] * long, b[1] - turn[1] * long];
  const path = Array.from({ length: STEPS + 1 }, (_, at): Point => {
    const [t, u] = [at / STEPS, 1 - at / STEPS];
    const mix = (p: number, q: number, r: number, s: number) =>
      u * u * u * p + 3 * u * u * t * q + 3 * u * t * t * r + t * t * t * s;
    const bend = beside ? dy : -dy;
    return [mix(a[0], a[0] + dx, tip[0], tip[0]), mix(a[1], a[1] + dy, tip[1] + bend, tip[1])];
  });
  const side = long / 2;
  return { path, wide, head: [b, [tip[0] - side, tip[1]], [tip[0] + side, tip[1]]] };
}

type Rect = { x: number; y: number; w: number; h: number };

/** Points on facing edges, toward each other, so that arrows to many do not start as one. */
function ends(from: Rect, to: Rect, down: boolean): [Point, Point] {
  const lean = (of: Rect, other: Rect) => {
    const away = other.x + other.w / 2 - (of.x + of.w / 2);
    return of.x + of.w / 2 + Math.max(-0.4, Math.min(0.4, away / 1200)) * of.w;
  };
  return [
    [lean(from, to), down ? from.y + from.h : from.y],
    [lean(to, from), down ? to.y : to.y + to.h],
  ];
}

/** Over the top, for boxes in one row. */
function sides(from: Rect, to: Rect): [Point, Point] {
  const right = to.x > from.x;
  const near = (of: Rect, right: boolean) => of.x + of.w * (right ? 0.8 : 0.2);
  return [
    [near(from, right), from.y],
    [near(to, !right), to.y],
  ];
}
