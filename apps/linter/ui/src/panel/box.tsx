import { type Box, ties } from "../repo/box";
import type { File } from "../repo/read";
import type { Tie } from "../repo/tie";
import { Files } from "./file";
import { Head } from "./head";
import { Swatch } from "./swatch";

type Props = {
  box: Box;
  onSelect: (file: File | null) => void;
  /** Looks at the package of this tie. */
  onTie: (tie: Tie) => void;
};

/** One package or cluster: what it uses, what uses it, and what is in it. */
export function Inside({ box, onSelect, onTie }: Props) {
  const lines = box.files.reduce((sum, file) => sum + file.lines, 0);
  return (
    <section>
      <Head
        title={box.name}
        onClose={() => {
          onSelect(null);
        }}
      />
      <p>
        {box.layer === null ? "" : `${box.layer}, `}
        {box.files.length.toLocaleString()} files, {lines.toLocaleString()} lines
      </p>
      <Ties title="Uses" hue="--ink" ties={ties(box, "uses")} onTie={onTie} />
      <Ties title="Used by" hue="--focus" ties={ties(box, "usedBy")} onTie={onTie} />
      <div className="links">
        <h3>Files {box.files.length}</h3>
        <Files files={box.files.toSorted((a, b) => b.lines - a.lines)} onSelect={onSelect} />
      </div>
    </section>
  );
}

type TiesProps = { title: string; hue: string; ties: Tie[] } & Pick<Props, "onTie">;

function Ties({ title, hue, ties, onTie }: TiesProps) {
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
                onTie(tie);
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
