// The packages links reach, each with how often, from the most.

import type { File, Link } from "./read";

/** A package, how often it is linked, and the files of it that are, the most first. */
export type Tie = { name: string; count: number; files: File[] };

/** `links` by the package of the file each reaches, the most first. */
export function tally(links: Link[]): Tie[] {
  const packages = new Map<string, Map<File, number>>();
  for (const { file, count } of links) {
    const files = packages.get(file.home) ?? new Map<File, number>();
    packages.set(file.home, files.set(file, (files.get(file) ?? 0) + count));
  }
  const tie = ([name, files]: [string, Map<File, number>]): Tie => {
    const sorted = [...files].sort(([, a], [, b]) => b - a);
    const count = sorted.reduce((sum, [, count]) => sum + count, 0);
    return { name, count, files: sorted.map(([file]) => file) };
  };
  return [...packages].map(tie).sort((a, b) => b.count - a.count);
}
