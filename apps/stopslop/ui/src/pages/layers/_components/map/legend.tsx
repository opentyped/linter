import styled from '@emotion/styled';
import Check from '@mui/icons-material/Check';
import Close from '@mui/icons-material/Close';
import Filter from '@mui/icons-material/FilterList';
import Button from '@mui/material/Button';
import IconButton from '@mui/material/IconButton';
import Popover from '@mui/material/Popover';
import { useId, useState } from 'react';

import { paint } from '@/theme';

const Key = styled.div`
  background: var(--surface);
  color: var(--ink);
  width: min(365px, 85vw);
  display: grid;
  grid-template-rows: auto minmax(0, 1fr);
  max-height: min(480px, 70dvh);
  header,
  li button {
    display: flex;
    align-items: center;
    gap: 9px;
  }
  header {
    strong {
      margin-right: auto;
    }
    padding: 8px 14px;
    border-bottom: 1px solid var(--line);
  }
  ul {
    list-style: none;
    padding: 6px;
    overflow: auto;
  }
  li button {
    width: 100%;
    padding: 7px;
    border: 0;
    border-radius: 5px;
    background: none;
    color: var(--ink);
    cursor: pointer;
    font: inherit;
    text-align: left;
    overflow-wrap: anywhere;
  }
  li button:hover {
    background: var(--plane);
  }
  li button[aria-pressed='false'] {
    color: var(--soft);
    i {
      background: transparent;
    }
  }
  li button[aria-pressed='false'] svg {
    visibility: hidden;
  }
  i {
    width: 11px;
    height: 11px;
    flex: none;
    border-radius: 3px;
    border: 1.5px solid currentColor;
    background: currentColor;
  }
  li svg {
    flex: none;
    margin-left: auto;
    color: var(--accent);
  }
`;

export type Filters = {
  hues: Map<string, string>;
  hidden: ReadonlySet<string>;
  onHidden: (hidden: ReadonlySet<string>) => void;
};

export function Legend({ hues, hidden, onHidden }: Filters) {
  const [anchor, setAnchor] = useState<HTMLButtonElement | null>(null);
  const id = useId();
  const close = () => {
    setAnchor(null);
  };
  return (
    <>
      <Button
        className="filter"
        title={hidden.size ? `Filter layers (${hidden.size} hidden)` : 'Filter layers'}
        aria-haspopup="dialog"
        aria-controls={anchor ? id : undefined}
        aria-expanded={!!anchor}
        onClick={(event) => {
          setAnchor(event.currentTarget);
        }}
        startIcon={<Filter />}
        disabled={!hues.size}
      >
        <span className="filter-label">
          {hidden.size ? `${hidden.size} hidden` : 'Filter layers'}
        </span>
      </Button>
      <Popover
        open={!!anchor}
        anchorEl={anchor}
        onClose={close}
        anchorOrigin={{ vertical: 'bottom', horizontal: 'left' }}
      >
        <Key className="legend" id={id} role="dialog" aria-label="Visible layers">
          <header>
            <strong>Visible layers</strong>
            <Button
              disabled={!hidden.size}
              onClick={() => {
                onHidden(new Set());
              }}
            >
              Show all
            </Button>
            <IconButton title="Close layer filters" size="small" onClick={close}>
              <Close fontSize="small" />
            </IconButton>
          </header>
          <ul>
            {[...hues].map(([layer, hue]) => (
              <li key={layer}>
                <button
                  aria-pressed={!hidden.has(layer)}
                  onClick={() => {
                    onHidden(hidden.symmetricDifference(new Set([layer])));
                  }}
                >
                  <i style={{ color: paint(hue) }} />
                  {layer}
                  <Check fontSize="small" />
                </button>
              </li>
            ))}
          </ul>
        </Key>
      </Popover>
    </>
  );
}
