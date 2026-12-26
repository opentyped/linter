import { request } from "./http";

export const code = {
  search: "code_search",
  outline: "code_outline",
  expand: "code_expand",
  impact: "code_impact",
} as const;
export const modes = Object.values(code);
export type Mode = (typeof modes)[number];
export function toolOrder(name: string) {
  const index = modes.findIndex((mode) => mode === name);
  return index < 0 ? modes.length : index;
}
export function isCode(name: string): name is Mode {
  return toolOrder(name) < modes.length;
}

export type Item = { target: string; label: string; role: string; source?: string; line?: number };
export type Group = { path: string; items: Item[] };
type Result = { files: Group[]; next?: number; notice?: string };
export type Query = (
  | { mode: typeof code.search; query: string; within?: string; limit?: number }
  | { mode: Exclude<Mode, typeof code.search>; targets: string[]; kind?: string; depth?: number }
) & { offset?: number };
export type Page = { query: Query; result: Result };
export type Go = (query: Query) => void;

export async function read(query: Query): Promise<Page> {
  const { mode, ...args } = query;
  const { result } = await request<{ result: string | Result }>(`/api/tools/${mode}`, args);
  const data = typeof result === "string" ? (JSON.parse(result) as Result) : result;
  if (!Array.isArray(data.files)) throw new Error("Expected a list of files from the code tool.");
  if (mode === code.outline) {
    const folder = (group: Group) => Number(group.items[0]?.role === "directory");
    data.files.sort((a, b) => folder(b) - folder(a));
  }
  return { query, result: data };
}

export function title(query: Query) {
  if (query.mode === code.search) return query.query;
  const [first, ...more] = query.targets;
  return more.length ? `${first ?? ""} +${more.length}` : first;
}

export function follow(item: Item): Query {
  return {
    mode: item.role === "directory" ? code.outline : code.expand,
    targets: [item.target],
  };
}
