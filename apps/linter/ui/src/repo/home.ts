// Where a file belongs: the package it is in, or one that has more to do with it.

import type { Box } from "./box";
import type { File, Repo } from "./read";
import { tally } from "./tie";

/**
 * The box of the package `files` are in, as the map is grouped: the outermost that holds the first
 * of them it can, and only files of that package. Grouped by cluster, it is the part of the package
 * in that file's cluster.
 */
export function box(boxes: Box[], files: File[]): Box | null {
  for (const file of files) {
    const own = (box: Box) => box.files.every((other) => other.home === file.home);
    const found = boxes.find((box) => box.files.includes(file) && own(box));
    if (found) return found;
  }
  return null;
}

/** A file that another package uses more than its own has to do with it. */
export type Stray = { file: File; by: string; count: number; own: number };

export function strays(repo: Repo): Stray[] {
  const strays = repo.files.flatMap((file): Stray[] => {
    const others = tally(
      file.usedBy.filter((link) => link.sure && !link.file.test && link.file.home !== file.home),
    );
    const near = [...file.uses, ...file.usedBy].filter((link) => link.file.home === file.home);
    const own = near.reduce((sum, link) => sum + link.count, 0);
    const [most] = others;
    return most && most.count > own && !file.test
      ? [{ file, by: most.name, count: most.count, own }]
      : [];
  });
  return strays.sort((a, b) => b.count - b.own - (a.count - a.own));
}

/** A package whose files do not all belong together: most do, these belong with others. */
export type Split = { name: string; file: File; with: string };

export function splits(repo: Repo): Split[] {
  const placed = repo.files.filter((file) => !file.test && file.cluster !== null);
  return [...Map.groupBy(placed, (file) => file.home)].flatMap(([name, files]) => {
    const groups = [...Map.groupBy(files, (file) => file.cluster ?? -1)];
    const lines = (files: File[]) => files.reduce((sum, file) => sum + file.lines, 0);
    const [, ...rest] = groups.sort(([, a], [, b]) => lines(b) - lines(a));
    return rest.flatMap(([cluster, files]) =>
      files.map((file) => ({ name, file, with: repo.clusters[cluster] ?? "" })),
    );
  });
}
