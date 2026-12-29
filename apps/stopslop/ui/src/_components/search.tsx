import styled from '@emotion/styled';
import Clear from '@mui/icons-material/Clear';
import Alert from '@mui/material/Alert';
import { useCallback, useContext, useRef, useState } from 'react';

import { rawTool, unavailableTargets } from '@/api/http';
import { annotationsLink, documentLink, validDocumentId } from '@/api/routes';
import { toolLabel } from '@/api/tools';
import { ProjectVersion, useResource } from '@/store/app';

import { type LibraryStatus, ReviewBadge } from './library';
import { Loading, progress } from './loading';
import { matchSummary, searchByIntent } from './studio/model';

export const docsSearch = 'docs_search';

export const annotationsSearch = 'annotations_search';

type Tool = typeof docsSearch | typeof annotationsSearch;

type DocumentMatch = { id: string; title: string; template: string; location: string };

type AnnotationMatch = {
  id: number;
  group: string;
  path: string;
  scope: 'lines' | 'file' | 'directory';
  start_line?: number;
  end_line?: number;
};

type Match = (DocumentMatch | AnnotationMatch) & {
  stale: boolean;
  workflow_id?: number;
  excerpt: string;
};

export type SearchResults = { ranking: 'text' | 'hybrid'; matches: Match[] };

function positive(value: unknown): value is number {
  return typeof value === 'number' && Number.isSafeInteger(value) && value > 0;
}

function isDocument(value: object): value is DocumentMatch {
  const { id, title, template, location } = value as Partial<DocumentMatch>;
  return (
    typeof id === 'string' &&
    validDocumentId(id) &&
    typeof title === 'string' &&
    typeof template === 'string' &&
    typeof location === 'string'
  );
}

function isAnnotation({ id, group, path, scope, start_line, end_line }: Partial<AnnotationMatch>) {
  if (!positive(id) || typeof group !== 'string' || typeof path !== 'string') return false;
  if (scope === 'file' || scope === 'directory')
    return start_line === undefined && end_line === undefined;
  return (
    scope === 'lines' &&
    positive(start_line) &&
    (end_line === undefined || (positive(end_line) && end_line >= start_line))
  );
}

function isMatch(tool: Tool, value: unknown): value is Match {
  if (!value || typeof value !== 'object') return false;
  const { stale, workflow_id, excerpt } = value as Partial<Match>;
  return (
    typeof stale === 'boolean' &&
    typeof excerpt === 'string' &&
    (workflow_id === undefined || positive(workflow_id)) &&
    (tool === docsSearch ? isDocument(value) : isAnnotation(value))
  );
}

export function isSearchResults(tool: string, value: unknown): value is SearchResults {
  if (tool !== docsSearch && tool !== annotationsSearch) return false;
  if (!value || typeof value !== 'object') return false;
  const { ranking, matches } = value as Partial<SearchResults>;
  return (
    (ranking === 'hybrid' || ranking === 'text') &&
    Array.isArray(matches) &&
    matches.every((item) => isMatch(tool, item)) &&
    new Set(matches.map((item) => item.id)).size === matches.length
  );
}

function decode(tool: Tool, text: string) {
  let value: unknown;
  try {
    value = JSON.parse(text);
  } catch {
    value = undefined;
  }
  if (!isSearchResults(tool, value)) throw new Error('Invalid search results.');
  return value;
}

type Row = { id: string | number };

function inLibrary<T extends Row>(data: SearchResults, rows: T[]) {
  // Keep the tool's order, but only offer rows that the reader can open in this view.
  const available = new Map(rows.map((row) => [row.id, row]));
  const matches = data.matches.filter((item) => available.has(item.id));
  const ranked = matches.flatMap(({ id }) => available.get(id) ?? []);
  return { results: { ranking: data.ranking, matches }, ranked };
}

export function useSearch<T extends Row>(
  tool: Tool,
  rows: T[] | undefined,
  status: LibraryStatus,
  run?: number,
  saving = false,
) {
  const [search, set] = useState('');
  const [attempt, request] = useState(0);
  const version = useContext(ProjectVersion);
  const query = search.trim();
  const count = rows?.length;
  const active = attempt > 0 && !!count && !saving;
  const load = useCallback(
    async (signal: AbortSignal) => {
      const input = {
        query,
        ...(status === 'review' && { stale: true }),
        ...(status === unavailableTargets && { availability: status }),
        ...(run && { workflow_id: run }),
      };
      return decode(tool, await rawTool(tool, input, signal));
    },
    [tool, query, status, run],
  );
  const { data, error } = useResource(load, version + attempt, active);
  const pending = active && !data && !error;
  const disabled = !query || count === 0 || pending || saving;

  function change(text: string) {
    set(text);
    request(0);
  }

  function submit() {
    if (!disabled) request((n) => n + 1);
  }

  return {
    tool,
    status,
    search,
    query: query.toLowerCase(),
    change,
    submit,
    disabled,
    active,
    error,
    ...(data && rows && inLibrary(data, rows)),
  };
}

type Search = ReturnType<typeof useSearch>;

export function SearchBox({ state }: { state: Search }) {
  const { tool, search, change, disabled, submit } = state;
  const label = toolLabel(tool);
  const input = useRef<HTMLInputElement>(null);

  function clear() {
    change('');
    input.current?.focus();
  }

  return (
    <form
      role="search"
      className="docs-row docs-search"
      onSubmit={(event) => {
        event.preventDefault();
        submit();
      }}
      onKeyDown={(event) => {
        if (event.key === 'Escape' && !event.nativeEvent.isComposing && search) {
          event.preventDefault();
          clear();
        }
      }}
    >
      <input
        ref={input}
        aria-label={label}
        placeholder={label}
        type="search"
        enterKeyHint="search"
        value={search}
        onChange={(event) => {
          change(event.target.value);
        }}
      />
      {search && (
        <button
          type="button"
          className="docs-btn"
          aria-label="Clear search"
          title="Clear search (Esc)"
          onClick={clear}
        >
          <Clear fontSize="small" />
        </button>
      )}
      <button
        type="submit"
        className="docs-btn"
        disabled={disabled}
        aria-label={searchByIntent}
        title={searchByIntent + ' (Enter)'}
      >
        By intent
      </button>
    </form>
  );
}

type Actions = {
  selected?: string | number;
  busy?: boolean;
  unavailable?: boolean;
  openDocument?: (id: string) => void;
  openAnnotation?: (id: number) => void;
};

export function IntentResults({ state, ...actions }: Actions & { state: Search }) {
  const { tool, results, error, submit } = state;
  if (error)
    return (
      <Alert severity="error" icon={false}>
        {error}
        <button type="button" className="docs-btn" onClick={submit}>
          Retry
        </button>
      </Alert>
    );
  if (!results)
    return (
      <Loading
        label={tool === docsSearch ? progress.documentSearch : progress.annotationSearch}
        inline
      />
    );
  return (
    <Results results={results} unavailable={state.status === unavailableTargets} {...actions} />
  );
}

function describe(item: Match) {
  if (isDocument(item))
    return { label: item.title || item.id, detail: item.id + ' · ' + item.template };
  const { path, scope, start_line, end_line } = item;
  const end = end_line && end_line !== start_line ? '–' + String(end_line) : '';
  const target = scope === 'lines' ? path + ':' + String(start_line) + end : scope + ' · ' + path;
  return { label: target, detail: item.group + ' · #' + String(item.id) };
}

function Result({
  item,
  selected,
  busy,
  unavailable,
  openDocument,
  openAnnotation,
}: Actions & { item: Match }) {
  const { id, stale, excerpt } = item;
  const { label, detail } = describe(item);
  const content = (
    <>
      <span>
        <strong>{label}</strong>
        {stale && !unavailable && <ReviewBadge />}
      </span>
      <small>{detail}</small>
      <span>{excerpt}</span>
    </>
  );
  if (!openDocument && !openAnnotation) {
    const href = typeof id === 'string' ? documentLink(id) : annotationsLink() + '/' + String(id);
    return <a href={href}>{content}</a>;
  }
  return (
    <button
      type="button"
      className="docs-item"
      disabled={busy}
      aria-current={selected === id}
      onClick={() => {
        if (typeof id === 'string') openDocument?.(id);
        else openAnnotation?.(id);
      }}
    >
      {content}
    </button>
  );
}

export function Results({ results, ...actions }: Actions & { results: SearchResults }) {
  const { matches } = results;
  return (
    <Matches open>
      <summary>
        <span role="status">{matchSummary(results)}</span>
      </summary>
      {matches.map((item) => (
        <Result key={item.id} item={item} {...actions} />
      ))}
    </Matches>
  );
}

const Matches = styled.details`
  summary {
    cursor: pointer;
    padding: 6px 4px;
    color: var(--soft);
    font-size: 12px;
    font-weight: 600;
  }
  a {
    display: block;
    text-decoration: none;
    color: var(--accent);
    padding: 8px;
    border-radius: 6px;
  }
  a:hover,
  summary:hover {
    background: var(--selected);
  }
  a,
  button {
    overflow-wrap: anywhere;
  }
  a > span:first-child,
  button > span:first-child {
    display: flex;
    align-items: baseline;
    flex-wrap: wrap;
    gap: 0 8px;
  }
  small {
    display: block;
  }
  .needs-review {
    color: light-dark(#975b00, #ffc574);
  }
  a > span:last-child,
  button > span:last-child {
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 3;
    overflow: hidden;
    margin-top: 3px;
    font-size: 12px;
    font-weight: 400;
    color: var(--soft);
  }
`;
