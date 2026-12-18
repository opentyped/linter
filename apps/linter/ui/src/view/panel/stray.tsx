import { useMemo } from "react";

import * as home from "../../repo/home";
import type { File, Repo } from "../../repo/read";
import { List } from "./list";

type Props = {
  repo: Repo;
  /** Those of what is looked at; `null` for all. */
  files: File[] | null;
  onSelect: (file: File) => void;
};

/**
 * Files that another package uses more than their own has to do with them: in all, or in what is
 * looked at.
 */
export function Strays({ repo, files, onSelect }: Props) {
  const all = useMemo(() => home.strays(repo), [repo]);
  const here = files && new Set(files);
  const strays = here ? all.filter((stray) => here.has(stray.file)) : all;
  if (!strays.length) return null;
  return (
    <section className="links">
      <h2>{strays.length.toLocaleString()} files are used more elsewhere than at home</h2>
      <List items={strays} size={44}>
        {({ file, by, count, own }) => (
          <button
            onClick={() => {
              onSelect(file);
            }}
          >
            {file.path}
            <p>
              {count}× by {by}, {own}× in its own package
            </p>
          </button>
        )}
      </List>
    </section>
  );
}
