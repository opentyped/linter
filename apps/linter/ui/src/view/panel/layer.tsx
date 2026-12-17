import type { Box } from "../../model/box";
import type { Layout } from "../../model/layout";

type Props = { layout: Layout; onSelect: (key: string) => void };

/** The map in words: each layer and what it uses, the topmost first. */
export function Layers({ layout, onSelect }: Props) {
  const { root, flows, up } = layout;
  const boxes = root.boxes.toSorted((a, b) => a.y - b.y || a.x - b.x);
  const against = [...up].sort((a, b) => b.count - a.count);
  return (
    <section className="links">
      <h2>{against.length ? "Layers that use one above them" : "No layer uses one above it"}</h2>
      <ul className="ties">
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
      <ul className="ties layers">
        {boxes.map((box) => {
          const uses = flows.filter((flow) => flow.from === box).sort((a, b) => b.count - a.count);
          return (
            <li key={box.key}>
              <button
                onClick={() => {
                  onSelect(box.key);
                }}
              >
                <b>{box.name}</b> {inside(box)}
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

const inside = ({ boxes, files }: Box) =>
  boxes.length ? `${boxes.length} parts, ${files.length} files` : `${files.length} files`;
