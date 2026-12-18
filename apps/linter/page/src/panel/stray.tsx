import { useMemo } from "react";

import type { File, Repo } from "../repo/read";
import { strays } from "../repo/stray";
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
  const all = useMemo(() => strays(repo), [repo]);
  const here = files && new Set(files);
  const list = here ? all.filter((stray) => here.has(stray.file)) : all;
  if (!list.length) return null;
  return (
    <section className="links">
      <h2>{list.length.toLocaleString()} files are used more elsewhere than at home</h2>
      <List items={list} size={44}>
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
