import type { File, Tie } from '@/api';

import { PackageCounts } from './counts';

/** One connected package and its files, ordered by reference count. */
export type Neighbor = { name: string; count: number; files: File[] };

/** Find the most connected package without ranking its individual files. */
export function strongest(ties: Tie[]): Pick<Neighbor, 'name' | 'count'> | undefined {
  const packages = new PackageCounts();
  for (const { file, count } of ties) packages.add(file.home, count);
  const best = packages.most();
  // Beyond exact integer precision, retain tally's per-file addition order.
  return best && !Number.isSafeInteger(best.count) ? tally(ties)[0] : best;
}

/** Rank packages by total references, then files within each package. */
export function tally(ties: Tie[]): Neighbor[] {
  const packages = new Map<string, Map<File, number>>();
  for (const { file, count } of ties) {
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
