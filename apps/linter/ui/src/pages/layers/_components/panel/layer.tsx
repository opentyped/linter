import type { Box } from "@/pages/layers/_components/map/tree";
import type { Layout } from "@/pages/layers/_components/map/layout";

type Props = { layout: Layout; onSelect: (key: string) => void };

/** The map in words: each layer and what it uses, the topmost first. */
export function Layers({ layout, onSelect }: Props) {
  const { root, flows, up } = layout;
  const boxes = root.boxes.toSorted((a, b) => a.y - b.y || a.x - b.x);
  const against = [...up].sort((a, b) => b.count - a.count);
  return (
    <section>
      <h2>{against.length ? "Layers that use one above them" : "No layer uses one above it"}</h2>
      <ul className="rows">
        {against.map(({ from, to, count }) => (
          <li key={`${from.key} ${to.key}`}>
            <button
              onClick={() => {
                onSelect(from.key);
              }}
            >
              <b className="against">{from.name}</b> uses {to.name} {count}×
            </button>
          </li>
        ))}
      </ul>
      <h3>From the top down</h3>
      <ul className="rows layers">
        {boxes.map((box) => {
          const uses = flows.filter((flow) => flow.from === box).sort((a, b) => b.count - a.count);
          return (
            <li key={box.key}>
              <button
                onClick={() => {
                  onSelect(box.key);
                }}
              >
                <b>{box.name}</b> {contents(box)}
                <p>
                  {uses.length
                    ? `uses ${uses.map((flow) => flow.to.name).join(", ")}`
                    : "uses nothing here"}
                </p>
              </button>
            </li>
          );
        })}
      </ul>
    </section>
  );
}

const contents = ({ boxes, files }: Box) =>
  boxes.length ? `${boxes.length} parts, ${files.length} files` : `${files.length} files`;
