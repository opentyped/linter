import Alert from "@mui/material/Alert";
import LinearProgress from "@mui/material/LinearProgress";
export const scrollable = "scrollable";

export type SpecNode = {
  name: string;
  args: string[];
  props: Record<string, string>;
  line: number;
  children: SpecNode[];
};
export type Architecture = {
  specTree: SpecNode[];
  specError?: string;
  spec: string;
  accepted: { rule: string; path: string; message: string }[];
  locked: boolean;
  project: string;
};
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
