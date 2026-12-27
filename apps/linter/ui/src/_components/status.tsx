import Alert from "@mui/material/Alert";
import LinearProgress from "@mui/material/LinearProgress";
import type { Schema, getArchitecture } from "@/api/http";
export const scrollable = "scrollable";

export type SpecNode = Schema["SpecNode"];
export type Architecture = Awaited<ReturnType<typeof getArchitecture>>;
export type Resource<T> = { data?: T; error?: string };

export function Status({ error }: { error?: string }) {
  return error ? <Alert severity="warning">{error}</Alert> : <LinearProgress />;
}

export function unavailable(arch: Resource<Architecture>) {
  if (!arch.data) return arch.error;
  if (!arch.data.spec.trim())
    return "No arch.spec found. Add a specification and lock it to see layers and issues.";
  if (!arch.data.locked) return "Lock arch.spec to see layers and issues.";
}
