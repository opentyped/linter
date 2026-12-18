import type { File } from "../../model/repo";
import type { Stray } from "../../model/home";
import { List } from "./list";

type Props = { strays: Stray[]; onSelect: (file: File) => void };

/** Files that another package uses more than their own has to do with them. */
export function Strays({ strays, onSelect }: Props) {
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
