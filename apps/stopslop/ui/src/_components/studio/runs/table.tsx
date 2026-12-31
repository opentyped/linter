import styled from '@emotion/styled';

const Scroll = styled.div`
  min-width: 0;
  max-height: 55vh;
  overflow: auto;
  border: 1px solid var(--line);
  border-radius: 6px;
  background: var(--surface);
  &:focus-visible {
    outline: 2px solid var(--focus);
    outline-offset: 2px;
  }
  table {
    width: 100%;
    border-spacing: 0;
    text-align: left;
    font-size: 13px;
    font-variant-numeric: tabular-nums;
  }
  th,
  td {
    min-width: 9ch;
    max-width: min(26ch, 55vw);
    padding: 8px 12px;
    vertical-align: top;
    white-space: pre-wrap;
    overflow-wrap: break-word;
  }
  th {
    position: sticky;
    top: 0;
    background: var(--plane);
    color: var(--soft);
    font-size: 12px;
    font-weight: 600;
  }
  td {
    border-top: 1px solid var(--line);
  }
  td[data-number='true'] {
    text-align: right;
  }
  tbody tr:hover {
    background: var(--plane);
  }
  ul {
    padding-inline-start: 1.2em;
  }
`;

export function cell(value: unknown) {
  if (value === undefined) return <small>Missing</small>;
  if (typeof value === 'string' && value.trim()) return value;
  if (Array.isArray(value) && value.length && value.every((item) => typeof item === 'string')) {
    return (
      <ul>
        {value.map((item, index) => (
          <li key={index}>{item.trim() ? item : JSON.stringify(item)}</li>
        ))}
      </ul>
    );
  }
  return <samp>{JSON.stringify(value)}</samp>;
}

function isRow(value: unknown): value is Record<string, unknown> {
  return value !== null && typeof value === 'object' && !Array.isArray(value);
}

export function table(name: string, rows: unknown[]) {
  if (!rows.length || !rows.every(isRow)) return;
  const columns = [...new Set(rows.flatMap(Object.keys))];
  // Disjoint keys can turn a small JSON page into millions of mostly empty cells.
  if (!columns.length || columns.length * rows.length > 10_000) return;
  const label = name || 'Task';
  return (
    <Scroll tabIndex={0} role="region" aria-label={`${label} results`}>
      <table aria-label={label}>
        <thead>
          <tr>
            {columns.map((key) => (
              <th key={key} scope="col">
                {key || '""'}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {rows.map((row, index) => (
            <tr key={index}>
              {columns.map((key) => {
                const value = Object.hasOwn(row, key) ? row[key] : undefined;
                return (
                  <td key={key} data-number={typeof value === 'number'}>
                    {cell(value)}
                  </td>
                );
              })}
            </tr>
          ))}
        </tbody>
      </table>
    </Scroll>
  );
}
