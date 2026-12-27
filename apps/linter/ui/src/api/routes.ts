// Vite and the browser share these routes without initializing the HTTP client.
// linter:allow resolved -- generated from the HTTP contract before type checking
import type { paths } from "./generated.ts";

export const OPENAPI = "/openapi.json" satisfies keyof paths;
export const MAP = "/map.json" satisfies keyof paths;
export const PROBLEMS = "/problems.json" satisfies keyof paths;

// Numeric workflow names and run IDs must have distinct addresses.
export const workflowsLink = "#/workflows";
export function runLink(id: number) {
  return `${workflowsLink}/run:${id}`;
}
