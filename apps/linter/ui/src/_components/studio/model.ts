import { request } from "@/api/http";

export type Skill = { id: string; body: string };
export type Task = {
  id: string;
  description: string;
  when: string;
  goal: string;
  done: string;
  skills: string[];
  delegate: boolean;
};
export type Step = { name: string; tasks: string[] };
export type Workflow = { id: string; description: string; steps: Step[] };
export type Item = {
  operation?: "interview" | "proposal" | "approval" | "goal" | "apply" | "verify" | null;
  position: number;
  stage: string;
  task: Task;
  status: string;
  note: string;
  lessons?: Skill[];
};
export type Run = { id: number; name: string; request: string; items: Item[] };
export type Catalog = { skills: Skill[]; tasks: Task[]; workflows: Workflow[]; runs: Run[] };
export type Kind = "skill" | "task" | "workflow";
export type Document = Skill | Task | Workflow;
export type Mark = "active" | "done" | "blocked" | "skipped";
export type Progress = { run: number; position: number; status: Mark; note: string };

export function blank(kind: Kind, group = ""): Document {
  const id = group ? group + "/" : "";
  if (kind === "skill") return { id, body: "" };
  if (kind === "task")
    return { id, description: "", when: "", goal: "", done: "", skills: [], delegate: false };
  return { id, description: "", steps: [{ name: "", tasks: [] }] };
}
export const part = /^[a-z0-9_-]+$/;
export function validId(id: string, kind: Kind) {
  const parts = id.split("/");
  return parts.length === (kind === "workflow" ? 1 : 2) && parts.every((x) => part.test(x));
}
export function current(run: Run) {
  return run.items.find((item) => item.status !== "done" && item.status !== "skipped");
}
export function api<T>(path: string, body?: unknown, remove = false): Promise<T> {
  return request<T>("/api/" + path, body, remove ? "DELETE" : "POST");
}
