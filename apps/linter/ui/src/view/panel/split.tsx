import type { File } from "../../model/repo";
import type { Split } from "../../model/home";
import { List } from "./list";

type Props = { parts: number; splits: Split[]; onSelect: (file: File) => void };

/** What the clusters say, in words. */
export function Splits({ parts, splits, onSelect }: Props) {
  const title = splits.length
    ? `${splits.length.toLocaleString()} files belong with another package`
    : "Every package is in one part";
  return (
    <section className="links">
      <h2>By what its files name, this code has {parts} parts</h2>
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
