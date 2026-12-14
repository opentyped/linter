// What a box or a file has to do with others: sums of the links between files.

import type { Box } from "./box";
import type { File, Link, Repo } from "./repo";

/** A package, how often it is linked, and the files of it that are, the most first. */
export type Tie = { name: string; count: number; files: File[] };

const home = (file: File) => file.places[0].instance;

/** The packages `box` uses, or is used by, itself left out. */
export function ties(box: Box, side: "uses" | "usedBy"): Tie[] {
  const inside = new Set(box.files);
  const links = box.files.flatMap((file) => file[side]);
  return sum(links.filter((link) => !inside.has(link.file)));
}

function sum(links: Link[]): Tie[] {
  const packages = new Map<string, Map<File, number>>();
  for (const { file, count } of links) {
    const files = packages.get(home(file)) ?? new Map<File, number>();
    packages.set(home(file), files.set(file, (files.get(file) ?? 0) + count));
  }
  const tie = ([name, files]: [string, Map<File, number>]): Tie => {
    const sorted = [...files].sort(([, a], [, b]) => b - a);
    const count = sorted.reduce((sum, [, count]) => sum + count, 0);
    return { name, count, files: sorted.map(([file]) => file) };
  };
  return [...packages].map(tie).sort((a, b) => b.count - a.count);
}

/** A file that another package uses more than its own has to do with it. */
export type Stray = { file: File; by: string; count: number; own: number };

export function strays(repo: Repo): Stray[] {
  const strays = repo.files.flatMap((file): Stray[] => {
    const others = sum(
      file.usedBy.filter((link) => link.sure && !link.file.test && home(link.file) !== home(file)),
    );
    const near = [...file.uses, ...file.usedBy].filter((link) => home(link.file) === home(file));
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
  return [...Map.groupBy(placed, home)].flatMap(([name, files]) => {
    const groups = [...Map.groupBy(files, (file) => file.cluster ?? -1)];
    const lines = (files: File[]) => files.reduce((sum, file) => sum + file.lines, 0);
    const [, ...rest] = groups.sort(([, a], [, b]) => lines(b) - lines(a));
    return rest.flatMap(([cluster, files]) =>
      files.map((file) => ({ name, file, with: repo.clusters[cluster] ?? "" })),
    );
  });
}
