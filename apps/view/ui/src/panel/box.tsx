import type { Box } from "../model/box";
import type { File } from "../model/repo";
import { type Tie, ties } from "../model/tie";
import { Files } from "./file";
import { Swatch } from "./swatch";

type Props = {
  box: Box;
  onSelect: (file: File | null) => void;
  /** Looks at the package of this name. */
  onPackage: (name: string) => void;
};

/** One package or cluster: what it uses, what uses it, and what is in it. */
export function Inside({ box, onSelect, onPackage }: Props) {
  const lines = box.files.reduce((sum, file) => sum + file.lines, 0);
  return (
    <section>
      <div className="title">
        <h2>{box.name}</h2>
        <button
          onClick={() => {
            onSelect(null);
          }}
        >
          Close
        </button>
      </div>
      <p>
        {box.layer === null ? "" : `${box.layer}, `}
        {box.files.length.toLocaleString()} files, {lines.toLocaleString()} lines
      </p>
      <Ties title="Uses" hue="--ink" ties={ties(box, "uses")} onPackage={onPackage} />
      <Ties title="Used by" hue="--focus" ties={ties(box, "usedBy")} onPackage={onPackage} />
      <div className="links">
        <h3>Files {box.files.length}</h3>
        <Files files={box.files.toSorted((a, b) => b.lines - a.lines)} onSelect={onSelect} />
      </div>
    </section>
  );
}

type TiesProps = { title: string; hue: string; ties: Tie[] } & Pick<Props, "onPackage">;

function Ties({ title, hue, ties, onPackage }: TiesProps) {
  const name = (file: File) => file.path.split("/").at(-1) ?? "";
  return (
    <div className="links">
      <h3>
        <Swatch hue={hue} />
        {title} {ties.length}
      </h3>
      <ul className="ties">
        {ties.map((tie) => (
          <li key={tie.name}>
            <button
              onClick={() => {
                onPackage(tie.name);
              }}
            >
              <b>{tie.name}</b> {tie.count}×<p>{tie.files.slice(0, 4).map(name).join(", ")}</p>
            </button>
          </li>
        ))}
      </ul>
    </div>
  );
}
