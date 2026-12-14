import type { File, Link } from "../model/repo";
import { List } from "./list";
import { Swatch } from "./swatch";

type Props = { file: File; onSelect: (file: File | null) => void };

/** One file, what it uses and what uses it. */
export function About({ file, onSelect }: Props) {
  return (
    <section>
      <div className="title">
        <h2>{file.path}</h2>
        <button
          onClick={() => {
            onSelect(null);
          }}
        >
          Close
        </button>
      </div>
      <p>
        {file.layer}, {file.lines.toLocaleString()} lines
      </p>
      <Links title="Uses" hue="--ink" links={file.uses} onSelect={onSelect} />
      <Links title="Used by" hue="--focus" links={file.usedBy} onSelect={onSelect} />
    </section>
  );
}

type LinksProps = Pick<Props, "onSelect"> & { title: string; hue: string; links: Link[] };

function Links({ title, hue, links, onSelect }: LinksProps) {
  const sure = links.filter((link) => link.sure);
  const sorted = sure.toSorted((a, b) => b.count - a.count).map((link) => link.file);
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
