import { useMemo } from "react";

import { strays } from "../../model/home";
import type { File, Problem, Repo } from "../../model/repo";
import { List } from "./list";
import { Strays } from "./stray";

type Props = {
  repo: Repo;
  /** `null` while the rules run. */
  problems: Problem[] | null;
  /** What is looked at: a file, a box of files, or all. */
  at: File | { files: File[] } | null;
  onSelect: (path: string) => void;
};

/** What is wrong, the new first, and what may be out of place: in all, or in what is looked at. */
export function Problems({ repo, problems, at, onSelect }: Props) {
  const lost = useMemo(() => strays(repo), [repo]);
  const files = at && ("path" in at ? [at] : at.files);
  const here = new Set(files?.map((file) => file.path));
  const within = (path: string) => !files || here.has(path);
  const shown = problems?.filter((problem) => within(problem.path));
  const title = files ? "problems here" : "problems";
  return (
    <>
      {shown ? (
        <section className="fill">
          <h2>{shown.length ? `${shown.length.toLocaleString()} ${title}` : "Nothing is wrong"}</h2>
          <List items={shown.toSorted((a, b) => Number(b.new) - Number(a.new))} size={84}>
            {({ path, line, rule, message, hint, new: fresh }) => (
              <div className="problem">
                <button
                  onClick={() => {
                    onSelect(path);
                  }}
                >
                  {line === null ? path : `${path}:${line}`}
                </button>
                <div className={fresh ? "new" : undefined}>{message}</div>
                <p>{hint === null ? rule : `${rule}: ${hint}`}</p>
              </div>
            )}
          </List>
        </section>
      ) : (
        <section>
          <h2>Checking…</h2>
        </section>
      )}
      <Strays
        strays={lost.filter((stray) => within(stray.file.path))}
        onSelect={(file) => {
          onSelect(file.path);
        }}
      />
    </>
  );
}
