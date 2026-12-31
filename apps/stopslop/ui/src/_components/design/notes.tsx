import styled from '@emotion/styled';
import Add from '@mui/icons-material/Add';
import { Alert, Button, TextField } from '@mui/material';
import { useState } from 'react';

import { ApiError, type KnowledgeTarget, type KnowledgeView, saveDesignNote } from '@/api/http';
import { draftGuard } from '@/route';
import { loadError } from '@/store/app';

import { Section } from './section';

const maxBytes = 8192;

type Owner = Pick<KnowledgeView, 'notes' | 'revision'> & {
  graph_name?: string;
  version?: string | null;
  name?: string;
};
type Props = { view: Owner; target: KnowledgeTarget; reload: () => void };
type Note = KnowledgeView['notes'][number];
type Failure = { revision: string; stale: boolean; message: string };
type Change =
  | { target: KnowledgeTarget; text: string }
  | { id: string; text: string }
  | { id: string; delete: true };

function address(target: KnowledgeTarget) {
  if ('concept' in target) return 'concept:' + target.concept;
  if ('assertion' in target) return 'assertion:' + target.assertion;
  return JSON.stringify([target.step.flow, target.step.step]);
}

export function Notes(props: Props) {
  const { view, target } = props;
  const key = address(target);
  const notes = view.notes.filter((note) => address(note.target) === key);
  if (view.version && !notes.length) return null;
  return (
    <Thread
      key={JSON.stringify([view.graph_name ?? view.name, view.version, key])}
      {...props}
      notes={notes}
    />
  );
}

function Thread({ view, target, reload, notes }: Props & { notes: Note[] }) {
  const [draft, edit] = useState<Note | 'new'>();
  const [failure, report] = useState<Failure>();
  const [busy, saving] = useState(false);
  const { graph_name: graph, name: flow, revision } = view;
  const error = failure?.revision === revision ? failure : undefined;
  const blocked = busy || error?.stale === true;
  const actions = !view.version && !draft;

  async function save(change: Change) {
    if (view.version || blocked) return;
    saving(true);
    report(undefined);
    try {
      await saveDesignNote({ graph, flow, revision, ...change });
      edit(undefined);
      reload();
    } catch (reason) {
      const stale = reason instanceof ApiError && reason.kind === 'aborted';
      report({ revision, stale, message: stale ? 'This revision changed.' : loadError(reason) });
    } finally {
      saving(false);
    }
  }

  function cancel() {
    edit(undefined);
    if (!error?.stale) report(undefined);
  }

  function remove(id: string) {
    if (window.confirm('Delete this note?')) void save({ id, delete: true });
  }

  return (
    <Panel aria-label="Notes" aria-busy={busy}>
      <header>
        <h3>Notes</h3>
        {actions && (
          <Button
            disabled={blocked}
            startIcon={<Add />}
            onClick={() => {
              edit('new');
            }}
          >
            Add note
          </Button>
        )}
      </header>
      {error && (
        <Alert
          severity={error.stale ? 'warning' : 'error'}
          action={<Button onClick={reload}>Refresh</Button>}
        >
          {error.message}
        </Alert>
      )}
      {draft ? (
        <Composer
          original={draft === 'new' ? undefined : draft}
          {...{ notes, target, busy, blocked, cancel, save }}
        />
      ) : (
        <draftGuard.UnsavedChanges dirty={false} saving={busy} />
      )}
      {notes.map((note) => (
        <Entry key={note.id} {...{ note, actions, blocked, edit, remove }} />
      ))}
    </Panel>
  );
}

type EntryProps = {
  note: Note;
  actions: boolean;
  blocked: boolean;
  edit: (note: Note) => void;
  remove: (id: string) => void;
};

function Entry({ note, actions, blocked, edit, remove }: EntryProps) {
  const user = note.author === 'user';
  return (
    <article>
      <header>
        <small>{user ? 'You' : 'Agent'}</small>
        {actions && user && (
          <Button
            disabled={blocked}
            onClick={() => {
              edit(note);
            }}
          >
            Edit
          </Button>
        )}
        {actions && (
          <Button
            color="error"
            disabled={blocked}
            onClick={() => {
              remove(note.id);
            }}
          >
            Delete
          </Button>
        )}
      </header>
      <p>{note.text}</p>
    </article>
  );
}

type ComposerProps = {
  notes: Note[];
  target: KnowledgeTarget;
  original?: Note;
  busy: boolean;
  blocked: boolean;
  cancel: () => void;
  save: (change: Change) => Promise<void>;
};

function changedSinceOpen(notes: Note[], original?: Note) {
  if (!original) return false;
  const current = notes.find((note) => note.id === original.id && note.author === 'user');
  return current?.text !== original.text;
}

function sizeError(text: string) {
  const bytes = new TextEncoder().encode(text).length;
  if (bytes > maxBytes) return `${bytes.toLocaleString()} / ${maxBytes.toLocaleString()} bytes`;
}

function Composer({ notes, target, original, busy, blocked, cancel, save }: ComposerProps) {
  const initial = original?.text ?? '';
  const [draft, update] = useState(initial);
  const changed = changedSinceOpen(notes, original);
  const editing = changed ? undefined : original;
  const text = draft.trim();
  const error = sizeError(text);
  const ready = !blocked && !!text && !error && text !== editing?.text;
  return (
    <form
      onSubmit={(event) => {
        event.preventDefault();
        if (ready) void save(editing ? { id: editing.id, text } : { target, text });
      }}
    >
      <draftGuard.UnsavedChanges dirty={draft !== initial} saving={busy} />
      {changed && <small>The original note changed or was removed.</small>}
      <TextField
        autoFocus
        fullWidth
        multiline
        minRows={2}
        maxRows={8}
        label={editing ? 'Edit note' : 'New note'}
        value={draft}
        error={!!error}
        helperText={error}
        disabled={busy}
        onChange={(event) => {
          update(event.target.value);
        }}
      />
      <footer>
        <Button disabled={busy} onClick={cancel}>
          Cancel
        </Button>
        <Button variant="contained" type="submit" disabled={!ready} loading={busy}>
          {changed ? 'Add as new' : original ? 'Save changes' : 'Add note'}
        </Button>
      </footer>
    </form>
  );
}

const Panel = styled(Section)`
  header,
  footer {
    display: flex;
    align-items: center;
    gap: 4px;
  }
  h3,
  small {
    margin-right: auto;
  }
  header button {
    min-width: 0;
    padding: 3px 6px;
  }
  article + article {
    border-top: 1px solid var(--line);
    padding-top: 8px;
  }
  article p {
    margin-top: 3px;
    color: var(--ink);
    font-size: 13px;
  }
  form {
    display: grid;
    gap: 8px;
    padding-top: 4px;
  }
  footer {
    justify-content: flex-end;
  }
`;
