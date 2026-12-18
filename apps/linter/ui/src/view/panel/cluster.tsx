import { useMemo } from "react";

import * as home from "../../model/home";
import type { File, Repo } from "../../model/repo";
import { List } from "./list";

type Props = { repo: Repo; onSelect: (file: File) => void };

/** What the clusters say, in words. */
export function Clusters({ repo, onSelect }: Props) {
  const splits = useMemo(() => home.splits(repo), [repo]);
  const title = splits.length
    ? `${splits.length.toLocaleString()} files belong with another package`
    : "Every package is in one part";
  return (
    <section className="links">
      <h2>By what its files name, this code has {repo.clusters.length} parts</h2>
      <p>Each is named after the package the rest of it is around.</p>
      <h2>{title}</h2>
      <List items={splits} size={44}>
        {({ name, file, with: other }) => (
          <button
            onClick={() => {
              onSelect(file);
            }}
          >
            {file.path}
            <p>
              is in {name}, and works with {other}
            </p>
          </button>
        )}
      </List>
    </section>
  );
}
