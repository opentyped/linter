import type { File, Repo, Tie } from '@/api';

import { strongest } from './neighbor';

/** A file used more by one outside package than by its own. */
export type Pull = { file: File; by: string; count: number; own: number };

/** Rank by the difference between outside uses and all ties within the file’s package. */
export function pulls(repo: Repo): Pull[] {
  const pulls: Pull[] = [];
  for (const file of repo.files) {
    if (file.test) continue;
    const most = strongest(
      file.usedBy.filter((tie) => tie.sure && !tie.file.test && tie.file.home !== file.home),
    );
    if (!most) continue;
    const samePackage = (sum: number, tie: Tie) =>
      tie.file.home === file.home ? sum + tie.count : sum;
    const outgoing = file.uses.reduce(samePackage, 0);
    const own = file.usedBy.reduce(samePackage, outgoing);
    if (most.count > own) pulls.push({ file, by: most.name, count: most.count, own });
  }
  return pulls.sort((a, b) => b.count - b.own - (a.count - a.own));
}
