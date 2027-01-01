import type { ReactNode } from 'react';

type Highlight = { current: boolean; active: boolean };

// Keep one flat list of stable keys so reordering a graph preserves keyboard focus.
// A selection rebuilds only its current and related elements.
export function highlights<Item extends { id: string }, Detail = never>(
  items: readonly Item[],
  draw: (item: Item, highlight: Highlight, detail?: Detail) => ReactNode,
) {
  const base = items.map((item) => draw(item, { current: false, active: false }));
  return (focus: string, active: ReadonlySet<string>, details?: ReadonlyMap<string, Detail>) =>
    items.map((item, i) => {
      const { id } = item;
      const current = id === focus;
      const related = active.has(id);
      if (!current && !related) return base[i];
      return draw(item, { current, active: related }, details?.get(id));
    });
}
