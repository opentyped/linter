// The files other packages pull on harder than their own does.

import type { File, Repo } from '@/api';

import { tally } from './neighbor';

/** A file that another package uses more than its own has to do with it. */
export type Pull = { file: File; by: string; count: number; own: number };

/** The files other packages pull on, the hardest pull first. */
export function pulls(repo: Repo): Pull[] {
  const pulls = repo.files.flatMap((file): Pull[] => {
    const others = tally(
      file.usedBy.filter((tie) => tie.sure && !tie.file.test && tie.file.home !== file.home),
    );
    const near = [...file.uses, ...file.usedBy].filter((tie) => tie.file.home === file.home);
    const own = near.reduce((sum, tie) => sum + tie.count, 0);
    const [most] = others;
    return most && most.count > own && !file.test
      ? [{ file, by: most.name, count: most.count, own }]
      : [];
  });
  return pulls.sort((a, b) => b.count - b.own - (a.count - a.own));
}
