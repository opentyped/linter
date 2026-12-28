import styled from '@emotion/styled';

import { paint } from '@/theme';

const Key = styled.ul`
  position: absolute;
  bottom: 12px;
  left: 12px;
  max-height: 60%;
  padding: 8px 10px;
  overflow: auto;
  border: 1px solid var(--line);
  border-radius: 8px;
  background: var(--surface);
  list-style: none;
  button {
    display: flex;
    align-items: center;
    gap: 7px;
    padding: 1px 2px;
    border: 0;
  }
  button[aria-pressed='false'] {
    opacity: 0.4;
  }
`;

type Props = {
  /** The name of each layer's color. */
  hues: Map<string, string>;
  hidden: ReadonlySet<string>;
  onHidden: (hidden: ReadonlySet<string>) => void;
};

/** The layers of the map by their colors: each hides or shows its files. */
export function Legend({ hues, hidden, onHidden }: Props) {
  return (
    <Key className="legend" aria-label="Layers">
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
    </Key>
  );
}
