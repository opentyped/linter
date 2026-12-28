import { createContext, useEffect, useMemo, useState } from 'react';

export type Resource<T> = { data?: T; error?: string };

export const ProjectVersion = createContext(0);

export function loadError(error: unknown) {
  const message =
    error instanceof Error ? error.toString() : typeof error === 'string' ? error : '';
  return message.trim() || 'Unable to load data.';
}

export function useResource<T>(
  loadData: (signal: AbortSignal) => Promise<T>,
  version: number,
  enabled = true,
  lifetime: 'project' | 'session' = 'project',
): Resource<T> {
  // Returning to a page starts a new read even if the project version is unchanged.
  const request = useMemo(() => ({ loadData, version, enabled }), [loadData, version, enabled]);
  const [state, set] = useState<Resource<T> & { request: typeof request }>();
  const cached =
    lifetime === 'session' && state?.request.loadData === loadData && state.data !== undefined;
  useEffect(() => {
    if (!request.enabled || cached) return;
    const controller = new AbortController();
    const finish = (result: Resource<T>) => {
      if (!controller.signal.aborted) set({ ...result, request });
    };
    const timer = window.setTimeout(() => {
      void request.loadData(controller.signal).then(
        (data) => {
          finish({ data });
        },
        (err: unknown) => {
          finish({ error: loadError(err) });
        },
      );
    }, 0);
    return () => {
      window.clearTimeout(timer);
      controller.abort();
    };
  }, [request, cached]);
  return enabled && state && (cached || state.request === request) ? state : {};
}
