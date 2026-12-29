import styled from '@emotion/styled';
import Alert from '@mui/material/Alert';
import { createContext, useContext, useState } from 'react';

import { ApiError, type Schema } from '@/api/http';

import { approvalFor, type Item, proposalFor, readyTasks, type Run } from './model';

type Draft = { run: number; position: number; snapshot: string; text: string };
type StoredDraft = Draft & { id: number; earlier: boolean };

function snapshot(run: Run, item: Item) {
  return JSON.stringify([
    run.name,
    run.request,
    item.position,
    item.task.id,
    item.operation,
    item.status,
    item.note,
    approvalFor(run, item) ?? proposalFor(run, item).text,
  ]);
}

function useDrafts() {
  const [notes, set] = useState<StoredDraft[]>([]);
  const [requests, setRequests] = useState<Schema['Start'][]>([]);

  function setRequest(name: string, request = '', mode = 'full') {
    setRequests((previous) => {
      const others = previous.filter((draft) => draft.name !== name);
      return request || mode !== 'full' ? [...others, { name, request, mode }] : others;
    });
  }

  function discard(note: StoredDraft) {
    set((previous) => previous.filter((entry) => entry !== note));
  }

  // Only one snapshot of a step is editable. Keep displaced notes read-only
  // even if the run later returns to the same status and evidence.
  function write(draft: Draft) {
    set((previous) => {
      const others = previous.flatMap((note) => {
        if (note.earlier || note.run !== draft.run || note.position !== draft.position) return note;
        return note.snapshot === draft.snapshot ? [] : { ...note, earlier: true };
      });
      const id = (previous[0]?.id ?? 0) + 1;
      return draft.text ? [{ ...draft, id, earlier: false }, ...others] : others;
    });
  }

  function submitted(mark: Record<string, unknown>) {
    const note = notes.find(
      (n) => !n.earlier && n.run === mark.run && n.position === mark.position,
    );
    if (!note) return;
    if (note.text === mark.note) {
      discard(note);
      return;
    }
    if (mark.note !== '') return;
    // Marking active can skip typing in the new snapshot.
    set((previous) => previous.map((n) => (n === note ? { ...n, earlier: true } : n)));
  }

  const unsaved = notes.length > 0 || requests.some((draft) => draft.request);
  return { notes, write, discard, submitted, requests, setRequest, unsaved };
}

export const Drafts = createContext<ReturnType<typeof useDrafts> | null>(null);

export function useRunRequest(name: string) {
  const drafts = useContext(Drafts);
  const draft = drafts?.requests.find((item) => item.name === name);
  const mode = draft?.mode ?? 'full';
  const request = draft?.request ?? '';
  return { request, mode, setRequest: drafts?.setRequest };
}

export function useProgressNote(run: Run, item: Item) {
  const drafts = useContext(Drafts);
  const key = snapshot(run, item);
  const note = drafts?.notes.find((n) => !n.earlier && n.run === run.id && n.snapshot === key);

  function write(text: string) {
    drafts?.write({ run: run.id, position: item.position, snapshot: key, text });
  }

  return [note?.text ?? '', write] as const;
}

export function EarlierNotes({ run }: { run: Run }) {
  const drafts = useContext(Drafts);
  const live = new Set(readyTasks(run).map((item) => snapshot(run, item)));
  return drafts?.notes
    .filter((n) => n.run === run.id && (n.earlier || !live.has(n.snapshot)))
    .map((n) => (
      <Alert
        severity="warning"
        key={n.id}
        onClose={() => {
          drafts.discard(n);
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
  if (error.kind === 'aborted') {
    return error.reason === 'stale_position' || error.reason === 'already_active';
  }
  return error.kind === 'failed_precondition' && error.reason === 'run_complete';
}

export function rejectedMark(error: ApiError, mark: Record<string, unknown>) {
  const { run, position, note } = mark;
  if (
    typeof run !== 'number' ||
    typeof position !== 'number' ||
    error.details.metadata?.run !== String(run) ||
    !changed(error)
  )
    return;
  return { run, position, note: typeof note === 'string' ? note : '', message: error.message };
}

type Refusal = NonNullable<ReturnType<typeof rejectedMark>>;

function refusalKey({ run, position, note }: Refusal) {
  return JSON.stringify([run, position, note]);
}

function retainNotes(previous: Refusal[], next: Refusal) {
  const key = refusalKey(next);
  return [...previous.filter((item) => item.note && refusalKey(item) !== key), next];
}

// Keep each rejected note until dismissed, even if another position changes.
export function useProgress() {
  const drafts = useDrafts();
  const [rejected, set] = useState<Refusal[]>([]);

  function recover(error: unknown, mark: Record<string, unknown>) {
    if (!(error instanceof ApiError)) return false;
    const refusal = rejectedMark(error, mark);
    if (!refusal) return false;
    drafts.submitted(mark);
    set((previous) => retainNotes(previous, refusal));
    return true;
  }

  function dismiss(item: Refusal) {
    set((previous) => previous.filter((entry) => entry !== item));
  }

  const notice =
    rejected.length > 0 &&
    rejected.map((item) => (
      <Alert
        key={refusalKey(item)}
        severity="warning"
        onClose={() => {
          dismiss(item);
        }}
      >
        Run #{item.run}, step {item.position} was not updated. {item.message}
        {item.note && (
          <details>
            <summary>Unsaved note</summary>
            <Note>{item.note}</Note>
          </details>
        )}
      </Alert>
    ));
  return { notice, recover, drafts, unsaved: drafts.unsaved || rejected.some((item) => item.note) };
}
