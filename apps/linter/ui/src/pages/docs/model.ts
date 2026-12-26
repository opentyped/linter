import { request } from "@/api/http";

export type Draft = {
  id: string;
  template: string;
  body: string;
  files: string[];
  package: string | null;
};
export type Summary = Omit<Draft, "body"> & {
  title: string;
  stale: boolean;
  changed: string[];
  revision: string;
};
export type Document = Summary & Draft;
export type Template = {
  id: string;
  description: string;
  starter: string;
  sections: string[];
  max_chars: number;
  min_files: number;
  max_files: number;
  package_allowed: boolean;
};
export type Catalog = { documents: Summary[]; templates: Template[]; packages: string[] };
export type Session = { draft: Draft; base?: Document; incoming?: Document };

async function tool<T>(name: string, args: unknown) {
  const { result } = await request<{ result: string }>(`/api/tools/docs_${name}`, args);
  return JSON.parse(result) as T;
}

export function list() {
  return tool<Pick<Catalog, "documents" | "packages">>("read", {});
}
export async function templates() {
  const data = await tool<Pick<Catalog, "templates">>("templates_read", {});
  return data.templates;
}
export const read = (id: string) => tool<Document>("read", { id });
export const slug = (id: string) => id.trim().replace(/\.md$/, "");

export function save({ draft, base }: Session) {
  const { id, template, body, files } = draft;
  return tool<Document>("save", {
    id: slug(id),
    template,
    body,
    files,
    package: draft.package ?? undefined,
    revision: base?.revision,
  });
}

export function start(template: Template): Session {
  const id = template.id === "goal" ? "goal" : "";
  return { draft: { id, template: template.id, body: template.starter, files: [], package: null } };
}

export function dirty({ base, draft }: Session) {
  if (!base) return true;
  return draft.body !== base.body || associationsChanged(base, draft);
}

export function reconcile(session: Session, current: Document): Session {
  if (!dirty(session)) return { base: current, draft: current };
  const incoming = session.base?.revision === current.revision ? undefined : current;
  return { ...session, incoming };
}

export function validPath(path: string) {
  return (
    new TextEncoder().encode(path).length <= 4096 &&
    !/[\\:\p{Cc}]|^arch\/arch\.db|\.(db|sqlite3?)$/iu.test(path) &&
    path.split("/").every((part) => part && !/[. ]$/.test(part) && part.toLowerCase() !== ".git")
  );
}

function structure(body: string, template: Template) {
  if (!body.trim() || body.includes("\0")) return "Enter nonempty text without null characters.";
  if (!template.sections.length) return;
  const [heading, ...lines] = body
    .trim()
    .split("\n")
    .map((line) => line.trim());
  if (!heading?.startsWith("# ")) return "Start with # followed by a title.";
  if (template.id === "goal" && heading !== "# Goal") return "Start with # Goal.";
  return checkSections(lines, template.sections);
}

function checkSections(lines: string[], sections: string[]) {
  let index = 0;
  let pending = "";
  let fence = "";
  for (const line of lines) {
    if (fence) {
      if (line === fence) fence = "";
    } else if (/^(```|~~~)/.test(line)) {
      fence = line.slice(0, 3);
    } else if (line.startsWith("## ")) {
      if (pending) return "Add content under ## " + pending;
      const name = line.slice(3);
      if (!sections.includes(name)) continue;
      if (name !== sections[index++])
        return "Use these sections once, in order — " + sections.join(", ");
      pending = name;
    } else if (line) {
      if (line.startsWith("# ")) return "Use a single title.";
      pending = "";
    }
  }
  return pending ? "Add content under ## " + pending : missingSection(sections[index]);
}
function missingSection(next?: string) {
  return next && "Add the heading ## " + next;
}

function associationsChanged(base: Document, draft: Draft) {
  return (
    base.package !== draft.package ||
    base.files.length !== draft.files.length ||
    base.files.some((file) => !draft.files.includes(file))
  );
}

function needsCorrection(base: Document, draft: Draft) {
  const words = (text: string) => text.trim().replace(/\s+/g, " ");
  return (base.stale || associationsChanged(base, draft)) && words(base.body) === words(draft.body);
}

export function problem({ draft, base }: Session, template: Template, catalog: Catalog) {
  const id = slug(draft.id);
  if (id.length > 256 || !/^[\w-]+(?:\/[\w-]+)*$/.test(id))
    return "Use a document ID like api/auth.";
  if ((id === "goal") !== (template.id === "goal")) return "Use goal for the project goal only.";
  if (!base && catalog.documents.some((doc) => slug(doc.id) === id))
    return "This document ID already exists.";
  const issue = associationIssue(draft, template, catalog);
  if (issue) return issue;
  if (Array.from(draft.body).length > template.max_chars)
    return "Shorten the document to fit the character limit.";
  if (base && needsCorrection(base, draft)) return "Update the text to reflect the file changes.";
  return structure(draft.body, template);
}

function associationIssue(draft: Draft, template: Template, catalog: Catalog) {
  if (draft.package && !template.package_allowed) return "Notes can only link to one file.";
  if (draft.package && !catalog.packages.includes(draft.package))
    return "Remove or replace the missing package.";
  if (draft.files.length < template.min_files) return "Link one file.";
  if (draft.files.length > template.max_files) return "Too many linked files.";
}
