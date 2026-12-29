import { defaultRangeExtractor, useVirtualizer } from '@tanstack/react-virtual';
import { type ReactNode, useRef } from 'react';

type Props<T> = { items: T[]; size: number; keepFirst?: boolean; children: (item: T) => ReactNode };

/** A list of any length: only what is in sight is on the page. */
export function List<T>({ items, size, keepFirst, children }: Props<T>) {
  const box = useRef<HTMLDivElement>(null);
  // eslint-disable-next-line react-hooks/incompatible-library -- its rows are never memoized
  const rows = useVirtualizer({
    count: items.length,
    getScrollElement: () => box.current,
    estimateSize: () => size,
    overscan: 8,
    // Down from the search input must reach result zero even after scrolling.
    rangeExtractor(range) {
      const indices = defaultRangeExtractor(range);
      if (keepFirst && indices[0] !== 0) indices.unshift(0);
      return indices;
    },
  });
  return (
    <div ref={box} className="list">
      <ul style={{ height: rows.getTotalSize() }}>
        {rows.getVirtualItems().map(({ index, key, start }) => {
          const item = items[index];
          return (
            <li
              key={key}
              ref={rows.measureElement}
              data-index={index}
              style={{ transform: `translateY(${start}px)` }}
            >
              {item !== undefined && children(item)}
            </li>
          );
        })}
      </ul>
    </div>
  );
}
