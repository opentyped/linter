import type { File, Tie } from "../repo";
import { Head } from "./head";
import { List } from "./list";
import { Swatch } from "./swatch";

type Props = { file: File; onSelect: (file: File | null) => void };

/** One file, what it uses and what uses it. */
export function About({ file, onSelect }: Props) {
  return (
    <section>
      <Head
        title={file.path}
        onClose={() => {
          onSelect(null);
        }}
      />
      <p>
        {file.layer}, {file.lines.toLocaleString()} lines
      </p>
      <Ties title="Uses" hue="--ink" ties={file.uses} onSelect={onSelect} />
      <Ties title="Used by" hue="--focus" ties={file.usedBy} onSelect={onSelect} />
    </section>
  );
}

type TiesProps = Pick<Props, "onSelect"> & { title: string; hue: string; ties: Tie[] };

function Ties({ title, hue, ties, onSelect }: TiesProps) {
  const sure = ties.filter((tie) => tie.sure);
  const sorted = sure.toSorted((a, b) => b.count - a.count).map((tie) => tie.file);
  return (
    <div className="links">
      <h3>
        <Swatch hue={hue} />
        {title} {sure.length}
      </h3>
      <Files files={sorted} onSelect={onSelect} />
    </div>
  );
}

export function Files({ files, onSelect }: { files: File[]; onSelect: Props["onSelect"] }) {
  return (
    <List items={files} size={24}>
      {(file) => (
        <button
          onClick={() => {
            onSelect(file);
          }}
        >
          {file.path}
        </button>
      )}
    </List>
  );
}
