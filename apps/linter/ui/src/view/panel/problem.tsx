import type { File, Problem } from "../../repo/read";
import { List } from "./list";

type Props = {
  /** `null` while the rules run. */
  problems: Problem[] | null;
  /** Those of what is looked at; `null` for all. */
  files: File[] | null;
  onSelect: (path: string) => void;
};

/** What is wrong, the new first: in all, or in what is looked at. */
export function Problems({ problems, files, onSelect }: Props) {
  if (!problems) {
    return (
      <section>
        <h2>Checking…</h2>
      </section>
    );
  }
  const here = files && new Set(files.map((file) => file.path));
  const shown = problems.filter((problem) => !here || here.has(problem.path));
  const title = here ? "problems here" : "problems";
  return (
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
  );
}
