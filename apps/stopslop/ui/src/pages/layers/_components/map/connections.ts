import type { File, Tie } from '@/api';

import type { Box, Tree } from './tree';

export type Direction = 'uses' | 'usedBy';

export type Reference = Tie & { local: File };

export type Connection = {
  target: Box | File;
  count: number;
  references: Reference[];
};

/**
 * The nearest group outside a selection can be a sibling, another top-level layer
 * or a file directly in its parent. Keep the actual pairs behind every total.
 */
export function connections(tree: Tree, box: Box, side: Direction): Connection[] {
  const local = new Set(box.files);
  const first = box.files[0];
  const parents = new Set(first && tree.chains.get(first));
  const links = new Map<Box | File, Connection>();
  for (const file of local) {
    for (const tie of file[side]) {
      if (local.has(tie.file)) continue;
      const chain = tree.chains.get(tie.file);
      const target = chain?.find((other) => !parents.has(other)) ?? tie.file;
      const group = links.get(target) ?? { target, count: 0, references: [] };
      group.count += tie.count;
      group.references.push({ ...tie, local: file });
      links.set(target, group);
    }
  }
  for (const group of links.values()) {
    group.references.sort((a, b) => Number(b.sure) - Number(a.sure) || b.count - a.count);
  }
  return [...links.values()].sort((a, b) => b.count - a.count);
}
