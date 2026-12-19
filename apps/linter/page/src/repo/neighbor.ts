// The packages links reach, each with how often, from the most.

import type { File, Link } from ".";

/** A package some files are tied to: how often, and which of its files, the most first. */
export type Neighbor = { name: string; count: number; files: File[] };

/** `links` by the package of the file each reaches, the most first. */
export function tally(links: Link[]): Neighbor[] {
  const packages = new Map<string, Map<File, number>>();
  for (const { file, count } of links) {
    const files = packages.get(file.home) ?? new Map<File, number>();
    packages.set(file.home, files.set(file, (files.get(file) ?? 0) + count));
  }
  const neighbor = ([name, files]: [string, Map<File, number>]): Neighbor => {
    const sorted = [...files].sort(([, a], [, b]) => b - a);
    const count = sorted.reduce((sum, [, count]) => sum + count, 0);
    return { name, count, files: sorted.map(([file]) => file) };
  };
  return [...packages].map(neighbor).sort((a, b) => b.count - a.count);
}
