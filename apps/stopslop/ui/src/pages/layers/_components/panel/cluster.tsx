import { useMemo } from 'react';

import type { Repo } from '@/api';
import { splits } from '@/api/cluster';

import { List } from './list';

type Props = { repo: Repo; onSelect: (path: string) => void };

/** What the clusters say, in words. */
export function Clusters({ repo, onSelect }: Props) {
  const all = useMemo(() => splits(repo), [repo]);
  const title = all.length
    ? `${all.length.toLocaleString()} files cluster away from their package`
    : 'Each package stays in one cluster';
  return (
    <section>
      <h2>How clusters form</h2>
      <p>
        Clusters collect files with strong mutual references. Each takes the name of its most
        referenced package.
      </p>
      <h2>{title}</h2>
      <List items={all} size={44}>
        {({ name, file, with: other }) => (
          <button
            onClick={() => {
              onSelect(file.path);
            }}
          >
            {file.path}
            <p>
              In {name}, grouped with {other}
            </p>
          </button>
        )}
      </List>
    </section>
  );
}
