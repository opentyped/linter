import { type Box, neighbors } from "../map/tree";
import type { File } from "../repo";
import type { Neighbor } from "../repo/neighbor";
import { Files } from "./file";
import { Head } from "./head";
import { Swatch } from "./swatch";

type Props = {
  box: Box;
  onSelect: (file: File | null) => void;
  /** Looks at the package of this neighbor. */
  onNeighbor: (neighbor: Neighbor) => void;
};

/** One package or cluster: what it uses, what uses it, and what is in it. */
export function Inside({ box, onSelect, onNeighbor }: Props) {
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
      <Neighbors
        title="Uses"
        hue="--ink"
        neighbors={neighbors(box, "uses")}
        onNeighbor={onNeighbor}
      />
      <Neighbors
        title="Used by"
        hue="--focus"
        neighbors={neighbors(box, "usedBy")}
        onNeighbor={onNeighbor}
      />
      <div className="links">
        <h3>Files {box.files.length}</h3>
        <Files files={box.files.toSorted((a, b) => b.lines - a.lines)} onSelect={onSelect} />
      </div>
    </section>
  );
}

type NeighborsProps = Pick<Props, "onNeighbor"> & {
  title: string;
  hue: string;
  neighbors: Neighbor[];
};

function Neighbors({ title, hue, neighbors, onNeighbor }: NeighborsProps) {
  const name = (file: File) => file.path.split("/").at(-1) ?? "";
  return (
    <div className="links">
      <h3>
        <Swatch hue={hue} />
        {title} {neighbors.length}
      </h3>
      <ul className="ties">
        {neighbors.map((neighbor) => (
          <li key={neighbor.name}>
            <button
              onClick={() => {
                onNeighbor(neighbor);
              }}
            >
              <b>{neighbor.name}</b> {neighbor.count}×
              <p>{neighbor.files.slice(0, 4).map(name).join(", ")}</p>
            </button>
          </li>
        ))}
      </ul>
    </div>
  );
}
