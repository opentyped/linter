// The way an arrow takes from one box to another: out of the bottom, into the top.

import type { Rect } from "./layout";
import type { Flow } from "./tree";

type Point = [number, number];

export function curve({ from, to, count }: Flow) {
  const wide = Math.min(8, 1 + Math.sqrt(count) / 3);
  const down = to.y > from.y + from.h / 2;
  const beside = Math.abs(to.y - from.y) < Math.min(from.h, to.h) / 2;
  const [[x, y], [endX, endY]] = beside ? sides(from, to) : ends(from, to, down);
  const bend = beside ? -30 : (endY - y) / 2;
  const length = 6 + wide * 1.5;
  const base = endY + (beside || down ? -length : length);
  const path = new Path2D();
  path.moveTo(x, y);
  path.bezierCurveTo(x, y + bend, endX, base + (beside ? bend : -bend), endX, base);
  const head = new Path2D();
  head.moveTo(endX, endY);
  head.lineTo(endX - length / 2, base);
  head.lineTo(endX + length / 2, base);
  head.closePath();
  return { path, wide, head };
}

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
