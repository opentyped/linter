import { Swatch } from "./swatch";

type Props = {
  /** The name of each layer's color. */
  hues: Map<string, string>;
  hidden: ReadonlySet<string>;
  onHidden: (hidden: ReadonlySet<string>) => void;
};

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
            <Swatch hue={hue} />
            {layer}
          </button>
        </li>
      ))}
    </ul>
  );
}
