import styled from '@emotion/styled';
import type { ComponentProps, ReactNode } from 'react';

import { unavailableTargets } from '@/api/http';

export const LibraryFrame = styled.div`
  --docs-blue: light-dark(#1759d9, #95bcff);
  --docs-tint: color-mix(in srgb, var(--docs-blue) 10%, var(--surface));
  --docs-border: color-mix(in srgb, var(--docs-blue) 10%, var(--line));
  container-type: inline-size;
  position: relative;
  display: flex;
  height: 100%;
  min-height: 0;
  min-width: 0;
  width: 100%;
  overflow: hidden;
  font-size: 13px;
  color: var(--ink);
  background: var(--surface);
  line-height: 1.45;
  .docs-library {
    flex: 0 0 var(--library-width, 260px);
    min-width: 0;
    padding: 14px 12px;
    border-right: 1px solid var(--docs-border);
    overflow: auto;
  }
  .docs-library,
  .docs-meta,
  .docs-files {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .docs-row {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .docs-grow,
  .docs-row input,
  .docs-work,
  .docs-editor,
  .docs-markdown {
    flex: 1;
    min-width: 0;
  }
  .docs-row input,
  .docs-run {
    padding: 8px 11px;
    border: 1px solid var(--edge, var(--line));
    border-radius: 7px;
    font: inherit;
    color: inherit;
    background: var(--surface);
  }
  .docs-search {
    gap: 2px;
  }
  .docs-search input::-webkit-search-cancel-button {
    display: none;
  }
  .docs-search .docs-btn {
    padding-inline: 5px;
    min-height: 36px;
  }
  .docs-search,
  .docs-filters {
    flex-shrink: 0;
  }
  .docs-filters,
  .docs-filters .docs-row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
  }
  .docs-filters [data-recovery] .docs-btn {
    padding-inline: 4px;
  }
  .docs-filters > :not(.docs-row) {
    flex: 1 1 130px;
    min-width: 0;
  }
  .docs-list {
    overflow-wrap: anywhere;
  }
  .docs-btn,
  .docs-item {
    border: 1px solid transparent;
    background: transparent;
    color: inherit;
    cursor: pointer;
    font: inherit;
    border-radius: 6px;
    padding: 6px 9px;
    text-decoration: none;
  }
  .docs-btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    font-size: 12px;
    font-weight: 600;
    color: var(--docs-blue);
    flex: none;
  }
  .docs-btn:disabled,
  .docs-item:disabled {
    opacity: 0.48;
    cursor: default;
  }
  .docs-item {
    text-align: left;
    display: block;
    width: 100%;
    overflow-wrap: anywhere;
  }
  .docs-item small,
  .docs-row small,
  .docs-list > small,
  .docs-files small,
  .docs-footer {
    display: block;
    font-size: 12px;
    color: var(--soft);
  }
  .docs-item small,
  .docs-item .docs-grow,
  .docs-bar strong {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .docs-item b,
  .docs-group:not([data-literal]),
  .docs-bar > span:not([role='status']) {
    text-transform: capitalize;
  }
  .docs-group {
    color: var(--soft);
    font-weight: 600;
    cursor: pointer;
    padding: 7px 10px;
    border-radius: 6px;
    overflow-wrap: anywhere;
  }
  .docs-list details + details {
    margin-top: 4px;
  }
  .docs-list details:not([open]):has([aria-current='true']) summary {
    color: var(--docs-blue);
  }
  .docs-group span {
    margin-left: 5px;
    font-weight: 400;
  }
  .docs-group:hover,
  .docs-btn:hover:enabled,
  .docs-item:hover:enabled {
    background: var(--selected);
  }
  .docs-btn[aria-pressed='false'] {
    color: var(--soft);
  }
  .docs-btn[aria-pressed='true'],
  .docs-item[aria-pressed='true'],
  .docs-item[aria-current='true'] {
    background: var(--docs-tint);
    color: var(--docs-blue);
    font-weight: 600;
  }
  .docs-new {
    border-color: color-mix(in srgb, var(--docs-blue) 48%, var(--line));
  }
  .docs-group:focus-visible,
  .docs-btn:focus-visible,
  .docs-item:focus-visible,
  .docs-run:focus-visible,
  .docs-list summary:focus-visible,
  .docs-row input:focus-visible {
    outline: 2px solid var(--docs-blue);
    outline-offset: 1px;
  }
  .docs-work,
  .docs-editor {
    min-height: 0;
    display: flex;
    flex-direction: column;
    overflow: auto;
  }
  .docs-work > p {
    margin: auto;
    padding: 20px;
    color: var(--soft);
  }
  .docs-bar {
    flex-wrap: wrap;
    flex-shrink: 0;
    gap: 8px;
    padding: 10px 20px;
    min-height: 54px;
    border-bottom: 1px solid var(--docs-border);
    color: var(--soft);
  }
  .docs-bar strong {
    font-size: 16px;
    font-weight: 600;
    color: var(--ink);
  }
  .draft-notice {
    flex: none;
    padding: 8px 16px;
    color: var(--soft);
    background: var(--plane);
  }
  .docs-bar > :first-child,
  .docs-footer > :first-child {
    margin-right: auto;
  }
  .docs-list .needs-review {
    color: light-dark(#975b00, #ffc574);
  }
  @container (max-width: 850px) {
    .docs-bar {
      padding-inline: 12px;
    }
  }
  @container (max-width: 690px) {
    .docs-library {
      flex-basis: 190px;
      padding-inline: 8px;
    }
  }
  @media (max-width: 680px) {
    flex-direction: column;
    .docs-library {
      flex: 0 0 min(44dvh, 295px);
      padding-block: 8px;
      gap: 6px;
      border-right: 0;
      border-bottom: 1px solid var(--docs-border);
    }
    .docs-work {
      flex: 1 1 0;
    }
    .docs-search input {
      font-size: 16px;
    }
    .docs-search .docs-btn,
    .docs-filters .docs-btn,
    .docs-list summary {
      min-height: 42px;
      min-width: 40px;
    }
  }
`;

export const linkedRun = 'Linked run';

export function Filters({ children }: { children: ReactNode }) {
  return <div className="docs-filters">{children}</div>;
}

export function RunFilter({
  rows,
  run,
  setRun,
}: {
  rows: { workflow_id?: number | null }[];
  run?: number;
  setRun: (id?: number) => void;
}) {
  const ids = new Set(rows.flatMap((row) => (row.workflow_id ? [row.workflow_id] : [])));
  if (run) ids.add(run);
  if (!ids.size) return null;
  return (
    <select
      className="docs-run"
      aria-label={linkedRun}
      value={run ?? ''}
      onChange={(event) => {
        setRun(Number(event.target.value) || undefined);
      }}
    >
      <option value="">All runs</option>
      {[...ids]
        .sort((a, b) => b - a)
        .map((id) => (
          <option key={id} value={id}>
            Run #{id}
          </option>
        ))}
    </select>
  );
}

export type LibraryStatus = 'all' | 'review' | typeof unavailableTargets;

export function StatusFilter({
  all,
  count,
  status,
  setStatus,
  recovery,
}: {
  all: number;
  count: number;
  status: LibraryStatus;
  setStatus: (value: LibraryStatus) => void;
  recovery?: boolean;
}) {
  const options: [LibraryStatus, string][] = [
    ['all', `${recovery ? 'Active' : 'All'} ${all}`],
    ['review', `${reviewLabel} ${count}`],
  ];
  if (recovery) options.push([unavailableTargets, 'Unavailable']);
  return (
    <div className="docs-row" data-recovery={recovery}>
      {options.map(([value, label]) => (
        <button
          key={value}
          className="docs-btn"
          aria-pressed={status === value}
          onClick={() => {
            setStatus(value);
          }}
        >
          {label}
        </button>
      ))}
    </div>
  );
}

export const reviewLabel = 'Needs review';

export function ReviewBadge() {
  return (
    <small className="needs-review" data-changed="true">
      {reviewLabel}
    </small>
  );
}

export const libraryId = 'docs-library';

export function LibrarySidebar({ label, children }: { label: string; children: ReactNode }) {
  return (
    <aside id={libraryId} className="docs-library" aria-label={label}>
      {children}
    </aside>
  );
}

export function GroupTitle({
  name,
  count,
  literal,
}: {
  name: string;
  count: number;
  literal?: boolean;
}) {
  return (
    <summary className="docs-group" data-literal={literal}>
      {name} <span>{count}</span>
    </summary>
  );
}

export function NewItem(props: ComponentProps<'button'>) {
  return <button type="button" className="docs-btn docs-new" {...props} />;
}

export function DraftNotice() {
  return (
    <div role="status" className="draft-notice">
      Your draft is outside the current filter.
    </div>
  );
}

export function LibraryHeader({ children }: { children: ReactNode }) {
  return <div className="docs-bar docs-row">{children}</div>;
}

export function LibraryFooter({ children }: { children: ReactNode }) {
  return <div className="docs-footer docs-row">{children}</div>;
}
