import { createSelection, type Schema } from "./http";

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

export type Item = Schema["CodeItem"];
export type Group = Schema["CodeGroup"];
// The form uses a mode field. The wire format uses that same mode as its single key.
type Form<T> = T extends object ? { mode: keyof T } & T[keyof T] : never;
export type Query = Form<Schema["SelectionRequest"]>;
export type Page = { query: Query; result: Schema["CodePage"] };
export type Go = (query: Query) => void;

function request(query: Query): Schema["SelectionRequest"] {
  switch (query.mode) {
    case code.search: {
      const { mode, ...args } = query;
      return { [mode]: args };
    }
    case code.outline: {
      const { mode, ...args } = query;
      return { [mode]: args };
    }
    case code.expand: {
      const { mode, ...args } = query;
      return { [mode]: args };
    }
    case code.impact: {
      const { mode, ...args } = query;
      return { [mode]: args };
    }
  }
}

export async function read(query: Query): Promise<Page> {
  const data = await createSelection(request(query));
  if (query.mode === code.outline) {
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
