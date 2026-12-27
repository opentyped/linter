import { PartialChecks } from "@/_components/report";
import type { File, Problem } from "@/api";
import { List } from "./list";

type Props = {
  skipped: string[];
  /** `null` while the rules run. */
  problems: Problem[] | null;
  /** Those of what is looked at; `null` for all. */
  files: File[] | null;
  onSelect: (path: string) => void;
};

/** What is wrong, the new first: in all, or in what is looked at. */
export function Problems({ problems, skipped, files, onSelect }: Props) {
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
      <h2>
        {shown.length || skipped.length
          ? `${shown.length.toLocaleString()} ${title}`
          : "Nothing is wrong"}
        <PartialChecks skipped={skipped} />
      </h2>
      <List items={shown.toSorted((a, b) => Number(a.known) - Number(b.known))} size={84}>
        {({ path, line, rule, message, hint, known }) => (
          <div className="problem">
            <button
              onClick={() => {
                onSelect(path);
              }}
            >
              {line === null ? path : `${path}:${line}`}
            </button>
            <div className={known ? undefined : "new"}>{message}</div>
            <p>{hint === null ? rule : `${rule}: ${hint}`}</p>
          </div>
        )}
      </List>
    </section>
  );
}
