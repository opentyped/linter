import { useEffect, useRef, useState } from 'react';

import { listLogs, type Schema } from '@/api/http';
import { assignmentParam } from '@/api/routes';
import { loadError } from '@/store/app';

export type Entry = Schema['LogEntry'];

export const filterNames = ['level', 'target', 'run', assignmentParam, 'field'] as const;

export type Filters = Partial<Record<(typeof filterNames)[number], string>>;

export type Query = Filters & { before?: number; after?: number };

type Page = { rows: Entry[]; older: boolean; newer: boolean };

function pageOf(page: Schema['LogsListResponse'], query: Query): Page {
  const more = page.next_cursor != null;
  if (query.after !== undefined) {
    return { rows: page.logs.toReversed(), older: true, newer: more };
  }
  return { rows: page.logs, older: more, newer: query.before !== undefined };
}

// Keep one page in memory. Every evicted row remains reachable via the last visible id.
async function readPage(signal: AbortSignal, query: Query & { limit: number }, page?: Page) {
  if (!page) return pageOf(await listLogs(signal, query), query);
  const { limit } = query;
  const after = page.rows[0]?.id ?? 0;
  const fresh = await listLogs(signal, { ...query, after });
  if (!fresh.logs.length) return page;
  // A burst larger than the visible page needs only the new head.
  if (fresh.next_cursor != null) {
    return pageOf(await listLogs(signal, query), query);
  }
  const rows = [...fresh.logs.toReversed(), ...page.rows];
  return { rows: rows.slice(0, limit), older: page.older || rows.length > limit, newer: false };
}

/** Mount once per query. Pause on historical pages, hidden tabs and while reading down a page. */
export function useLogs(query: Query, limit: number) {
  const [page, show] = useState<Page>();
  const [error, fail] = useState<string>();
  const [attempt, retry] = useState(0);
  const paused = useRef(false);

  useEffect(() => {
    const controller = new AbortController();
    const { signal } = controller;
    let timer: number | undefined;
    let busy = false;
    let current: Page | undefined;
    const live = query.before === undefined && query.after === undefined;

    function refresh() {
      if (busy || document.hidden || signal.aborted || (current && !live)) return;
      if (current && paused.current) {
        window.clearTimeout(timer);
        timer = window.setTimeout(refresh, 5000);
      } else void read();
    }

    async function read() {
      window.clearTimeout(timer);
      busy = true;
      try {
        const next = await readPage(signal, { ...query, limit }, current);
        if (signal.aborted) return;
        if (!current || !paused.current) {
          current = next;
          show(next);
        }
        fail(undefined);
        if (live) {
          timer = window.setTimeout(refresh, 5000);
        }
      } catch (reason) {
        if (!signal.aborted) fail(loadError(reason));
      } finally {
        busy = false;
      }
    }

    refresh();
    document.addEventListener('visibilitychange', refresh);
    return () => {
      controller.abort();
      window.clearTimeout(timer);
      document.removeEventListener('visibilitychange', refresh);
    };
  }, [query, limit, attempt]);

  return {
    page,
    error,
    retry: () => {
      retry((n) => n + 1);
    },
    pause: (away: boolean) => {
      paused.current = away;
    },
  };
}

export function duration(ms?: string) {
  if (ms === undefined) return '';
  return Number(ms) >= 1000 ? (Number(ms) / 1000).toFixed(1) + ' s' : ms + ' ms';
}
