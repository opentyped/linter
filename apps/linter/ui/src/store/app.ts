import { createContext, useEffect, useState } from "react";
import type { Resource } from "@/_components/status";
export const ProjectVersion = createContext(0);

export function useResource<T>(
  loadData: () => Promise<T>,
  version: number,
  enabled = true,
  lifetime: "project" | "session" = "project",
): Resource<T> {
  const [state, set] = useState<Resource<T> & { version: number }>();
  const cached = lifetime === "session" && state?.data !== undefined;
  useEffect(() => {
    if (!enabled || cached) return;
    let live = true;
    const finish = (result: Resource<T>) => {
      if (live) set({ ...result, version });
    };
    const timer = window.setTimeout(() => {
      void loadData().then(
        (data) => {
          finish({ data });
        },
        (err: unknown) => {
          finish({ error: String(err) });
        },
      );
    }, 0);
    return () => {
      clearTimeout(timer);
      live = false;
    };
  }, [loadData, version, enabled, cached]);
  return enabled && state && (cached || state.version === version) ? state : {};
}
