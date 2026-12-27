import { useEffect, useMemo, useState } from "react";
import { getRun, listRuns } from "@/api/http";

import { current, type Run, type RunSummary } from "./model";

// Match the request as well as ignoring late responses. A previous selection
// must never expose its actions while the new selection is loading.
export function useRead<T>(load: (key: number) => Promise<T>, key?: number) {
  const request = useMemo(() => ({ key, load }), [key, load]);
  const [result, set] = useState<{ request: typeof request; data?: T; error?: string }>();
  useEffect(() => {
    if (request.key === undefined) return;
    let live = true;
    void request.load(request.key).then(
      (data) => {
        if (live) set({ request, data });
      },
      (reason: unknown) => {
        if (live) set({ request, error: String(reason) });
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
  return { data: state?.data, error: state?.error, replace };
}

export function useHistory(active: boolean, selected?: number) {
  const [attempt, retry] = useState(0);
  const [updated, set] = useState<Run>();
  const list = useRead(listRuns, active ? attempt : undefined);
  const runs = list.data ?? [];
  const id = selectedId(runs, selected);
  const saved = updated?.id === id ? updated : undefined;
  const detail = useRead(getRun, saved ? undefined : id);
  function refresh() {
    set(undefined);
    retry((n) => n + 1);
  }
  function accept(run: Run) {
    set(run);
    if (list.data) {
      const summary = { id: run.id, name: run.name, status: current(run)?.status ?? "complete" };
      list.replace(runs.map((row) => (row.id === run.id ? summary : row)));
    }
  }
  return {
    runs,
    id,
    data: saved ?? detail.data,
    error: list.error ?? detail.error,
    loading: !list.data || (id !== undefined && !saved && !detail.data),
    refresh,
    clearDetail: () => {
      set(undefined);
    },
    accept,
  };
}

function selectedId(runs: RunSummary[], selected?: number) {
  return runs.find((row) => row.id === selected)?.id ?? runs[0]?.id;
}
