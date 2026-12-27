import styled from "@emotion/styled";
import Alert from "@mui/material/Alert";
import { createContext, useContext, useState } from "react";
import { ApiError } from "@/api/http";

import { current, proposalFor, type Run, type Item } from "./model";

type Draft = { run: number; position: number; snapshot: string; text: string };

function snapshot(run: Run, item: Item) {
  return JSON.stringify([
    run.name,
    run.request,
    item.position,
    item.task.id,
    item.operation,
    item.status,
    item.note,
    proposalFor(run, item).text,
  ]);
}

function useDrafts() {
  const [notes, set] = useState<Draft[]>([]);
  function write(draft: Draft) {
    set((previous) => {
      const others = previous.filter((n) => n.run !== draft.run || n.snapshot !== draft.snapshot);
      return draft.text ? [draft, ...others] : others;
    });
  }
  function submitted(mark: Record<string, unknown>) {
    set((previous) =>
      previous.filter(
        (n) => n.run !== mark.run || n.position !== mark.position || n.text !== mark.note,
      ),
    );
  }
  return { notes, write, submitted };
}

export const Drafts = createContext<ReturnType<typeof useDrafts> | null>(null);

export function useProgressNote(run: Run, item: Item) {
  const drafts = useContext(Drafts);
  const key = snapshot(run, item);
  const note = drafts?.notes.find((n) => n.run === run.id && n.snapshot === key);
  function write(text: string) {
    drafts?.write({ run: run.id, position: item.position, snapshot: key, text });
  }
  return [note?.text ?? "", write] as const;
}

export function EarlierNotes({ run }: { run: Run }) {
  const drafts = useContext(Drafts);
  const step = current(run);
  const key = step && snapshot(run, step);
  return drafts?.notes
    .filter((n) => n.run === run.id && n.snapshot !== key)
    .map((n) => (
      <Alert
        severity="warning"
        key={n.snapshot}
        onClose={() => {
          drafts.write({ ...n, text: "" });
        }}
      >
        <details>
          <summary>Unsaved note from step {n.position} before the run changed</summary>
          <Note>{n.text}</Note>
        </details>
      </Alert>
    ));
}

const Note = styled.pre`
  max-height: 8rem;
  overflow: auto;
  white-space: pre-wrap;
  overflow-wrap: anywhere;
`;

function changed(error: ApiError) {
  if (error.kind === "aborted") {
    return error.reason === "stale_position" || error.reason === "already_active";
  }
  return error.kind === "failed_precondition" && error.reason === "run_complete";
}

export function rejectedMark(error: ApiError, mark: Record<string, unknown>) {
  const { run, position, note } = mark;
  if (
    typeof run !== "number" ||
    typeof position !== "number" ||
    error.details.metadata?.run !== String(run) ||
    !changed(error)
  )
    return;
  return { run, position, note: typeof note === "string" ? note : "", message: error.message };
}

// A rejected note stays associated with the old position, never the refreshed form.
export function useProgress() {
  const drafts = useDrafts();
  const [rejected, set] = useState<ReturnType<typeof rejectedMark>>();
  function recover(error: unknown, mark: Record<string, unknown>) {
    if (!(error instanceof ApiError)) return false;
    const refusal = rejectedMark(error, mark);
    if (!refusal) return false;
    drafts.submitted(mark);
    set(refusal);
    return true;
  }
  const notice = rejected && (
    <Alert
      severity="warning"
      onClose={() => {
        set(undefined);
      }}
    >
      Run #{rejected.run}, step {rejected.position} was not updated. {rejected.message}
      {rejected.note && (
        <details>
          <summary>Unsaved note</summary>
          <Note>{rejected.note}</Note>
        </details>
      )}
    </Alert>
  );
  return { notice, recover, drafts };
}
