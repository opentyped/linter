// A file used more by another package than by its own.

import type { File, Repo } from "./read";
import { tally } from "./tie";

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
