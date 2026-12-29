import { useEffect, useMemo, useState } from 'react';

import { ApiError, getRun, listRuns } from '@/api/http';
import { loadError } from '@/store/app';

import { current, type Run } from './model';

// Match the request as well as ignoring late responses. A previous selection
// must never expose its actions while the new selection is loading.
export function useRead<T>(load: (key: number) => Promise<T>, key?: number, revision = 0) {
  const request = useMemo(() => ({ key, load, revision }), [key, load, revision]);
  const [result, set] = useState<{ request: typeof request; data?: T; error?: Error }>();
  useEffect(() => {
    if (request.key === undefined) return;
    let live = true;
    void request.load(request.key).then(
      (data) => {
        if (live) set({ request, data });
      },
      (reason: unknown) => {
        if (!live) return;
        const error = reason instanceof Error ? reason : new Error(String(reason));
        set({ request, error });
      },
    );
    return () => {
      live = false;
    };
  }, [request]);
  const state = result?.request === request ? result : undefined;

  function replace(data: T) {
    set({ request, data });
  }

  const failure = state?.error;
  return { data: state?.data, error: failure && loadError(failure), failure, replace };
}

export function missingRun(error: Error | undefined, id?: number) {
  if (!(error instanceof ApiError) || error.kind !== 'not_found' || error.reason !== 'missing_run')
    return;
  const meta = error.details.metadata;
  if (meta?.run !== String(id)) return;
  if (meta.latest === undefined) return { latest: undefined };
  const latest = Number(meta.latest);
  if (Number.isSafeInteger(latest) && latest > 0 && latest !== id) return { latest };
}

export function useHistory(active: boolean, selected?: number) {
  const [attempt, retry] = useState(0);
  const [updated, set] = useState<Run>();
  const list = useRead(listRuns, active ? attempt : undefined);
  const runs = list.data ?? [];
  const id = selected ?? runs[0]?.id;
  const saved = updated?.id === id ? updated : undefined;
  const detail = useRead(getRun, saved ? undefined : id, attempt);
  const data = saved ?? detail.data;
  const status = list.error ? list : detail;

  function refresh() {
    set(undefined);
    retry((n) => n + 1);
  }

  function accept(run: Run) {
    set(run);
    if (list.data && run.id !== id) {
      // Starting from a run changes both the list and the previous run's status.
      retry((n) => n + 1);
    } else if (list.data) {
      const summary = { id: run.id, name: run.name, status: current(run)?.status ?? 'complete' };
      list.replace(runs.map((row) => (row.id === run.id ? summary : row)));
    }
  }

  return {
    runs,
    id,
    data,
    error: status.error,
    missing: missingRun(status.failure, id),
    loading: !list.data || (id !== undefined && !data),
    refresh,
    clearDetail: () => {
      set(undefined);
    },
    accept,
  };
}
