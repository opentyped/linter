import { paint } from "../../model/theme";

type Props = {
  /** The name of each layer's color. */
  hues: Map<string, string>;
  hidden: ReadonlySet<string>;
  onHidden: (hidden: ReadonlySet<string>) => void;
};

/** The layers of the map by their colors: each hides or shows its files. */
export function Legend({ hues, hidden, onHidden }: Props) {
  return (
    <ul className="legend" aria-label="Layers">
      {[...hues].map(([layer, hue]) => (
        <li key={layer}>
          <button
            aria-pressed={!hidden.has(layer)}
            onClick={() => {
              onHidden(hidden.symmetricDifference(new Set([layer])));
            }}
          >
            <i className="swatch" style={{ background: paint(hue) }} />
            {layer}
          </button>
        </li>
      ))}
    </ul>
  );
}
