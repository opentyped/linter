import type { File, Repo } from '@/api';

import { PackageCounts } from './counts';

/** A file outside the cluster containing most of its package’s lines. */
export type Split = { name: string; file: File; with: string };

/** Name each cluster after the package with the most incoming references. */
export function clusters(files: File[]): string[] {
  const named: PackageCounts[] = [];
  for (const { cluster, home, usedBy } of files) {
    if (cluster === null) continue;
    const packages = (named[cluster] ??= new PackageCounts());
    const count = usedBy.reduce((sum, tie) => sum + tie.count, 0);
    packages.add(home, count);
  }
  return named.map((packages) => packages.most()?.name ?? '');
}

/** Group outlying files by package and identify their actual cluster. */
export function splits(repo: Repo): Split[] {
  const placed = repo.files.filter((file) => !file.test && file.cluster !== null);
  return [...Map.groupBy(placed, (file) => file.home)].flatMap(([name, files]) => {
    const groups = Map.groupBy(files, (file) => file.cluster ?? -1);
    if (groups.size === 1) return [];
    const ranked = [...groups].map(([cluster, files]) => ({
      cluster,
      files,
      lines: files.reduce((sum, file) => sum + file.lines, 0),
    }));
    ranked.sort((a, b) => b.lines - a.lines);
    return ranked
      .slice(1)
      .flatMap(({ cluster, files }) =>
        files.map((file) => ({ name, file, with: repo.clusters[cluster] ?? '' })),
      );
  });
}
