// The clusters the files fall into, each named after a package, and the files in another cluster
// than most of their package.

import type { File, Repo } from '@/api';

/**
 * A file of a package whose files do not all belong together: most do, this one belongs with
 * others.
 */
export type Split = { name: string; file: File; with: string };

/** The package each cluster is around: the one whose files the others name most. */
export function clusters(files: File[]): string[] {
  const named: Map<string, number>[] = [];
  for (const { cluster, home, usedBy } of files) {
    if (cluster === null) continue;
    const packages = (named[cluster] ??= new Map<string, number>());
    const count = usedBy.reduce((sum, tie) => sum + tie.count, 0);
    packages.set(home, (packages.get(home) ?? 0) + count);
  }
  const most = (packages: Map<string, number>) => [...packages].sort(([, a], [, b]) => b - a)[0];
  return named.map((packages) => most(packages)?.[0] ?? '');
}

/** The files of each package that are in another cluster than most of its lines. */
export function splits(repo: Repo): Split[] {
  const placed = repo.files.filter((file) => !file.test && file.cluster !== null);
  return [...Map.groupBy(placed, (file) => file.home)].flatMap(([name, files]) => {
    const groups = [...Map.groupBy(files, (file) => file.cluster ?? -1)];
    const lines = (files: File[]) => files.reduce((sum, file) => sum + file.lines, 0);
    const [, ...rest] = groups.sort(([, a], [, b]) => lines(b) - lines(a));
    return rest.flatMap(([cluster, files]) =>
      files.map((file) => ({ name, file, with: repo.clusters[cluster] ?? '' })),
    );
  });
}
