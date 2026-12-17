import type { Problem } from "../../model/repo";
import { List } from "./list";

/** `null` while the rules run. */
type Props = { title: string; problems: Problem[] | null; onSelect: (path: string) => void };

/** Problems, the new ones first. */
export function Problems({ title, problems, onSelect }: Props) {
  if (!problems) {
    return (
      <section>
        <h2>Checking…</h2>
      </section>
    );
  }
  const sorted = problems.toSorted((a, b) => Number(b.new) - Number(a.new));
  return (
    <section className="fill">
      <h2>
        {problems.length ? `${problems.length.toLocaleString()} ${title}` : "Nothing is wrong"}
      </h2>
      <List items={sorted} size={84}>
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
