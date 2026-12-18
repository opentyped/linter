// A file in another cluster than most of its package.

import type { File, Repo } from "./read";

/**
 * A file of a package whose files do not all belong together: most do, this one belongs with
 * others.
 */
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
