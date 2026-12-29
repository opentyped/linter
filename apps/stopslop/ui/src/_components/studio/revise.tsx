import styled from '@emotion/styled';
import { Alert, Button, TextField } from '@mui/material';
import { useEffect, useRef } from 'react';

import { Loading, runLabels } from '@/_components/loading';
import { trimWhitespace } from '@/_components/markdown/whitespace';
import { ApiError, type Schema } from '@/api/http';

import { missingRun } from './history';
import { current, type Run, runLink } from './model';

export const reviseLabel = 'Revise requirements';

export function ReplacementLink({ id }: { id: number }) {
  return <Button href={runLink(id)}>Replaced by run #{id}</Button>;
}

type Props = {
  run: Run;
  request: string;
  saving: boolean;
  error: string | ApiError;
  edit: (text: string) => void;
  cancel: (stale: boolean) => void;
  start: (body: Schema['Start']) => void;
};

export function ReviseRequirements({ run, request, saving, error, edit, cancel, start }: Props) {
  const dialog = useRef<HTMLDialogElement>(null);
  const stale =
    error instanceof ApiError &&
    (!!missingRun(error, run.id) ||
      !!error.details.fields?.some(({ field }) => field === 'previous_run'));
  const ready = !stale && !saving && !!trimWhitespace(request);

  function close() {
    if (!saving) cancel(stale);
  }

  useEffect(() => {
    const element = dialog.current;
    if (element && !element.open) element.showModal();
  }, []);

  return (
    <Modal
      ref={dialog}
      aria-labelledby="revise-title"
      aria-describedby="revise-effect"
      onCancel={(event) => {
        event.preventDefault();
        close();
      }}
    >
      <form
        onSubmit={(event) => {
          event.preventDefault();
          if (ready) start({ name: run.name, mode: run.mode, request, previous_run: run.id });
        }}
      >
        <header>
          <h2 id="revise-title">{reviseLabel}</h2>
          <p id="revise-effect">
            Start <strong>{run.name}</strong> in {run.mode} mode. Run #{run.id}{' '}
            {current(run) ? 'will be archived.' : 'stays complete.'}
          </p>
        </header>
        <TextField
          autoFocus
          required
          multiline
          minRows={4}
          maxRows={10}
          label="New requirements"
          helperText="Include the full goal and constraints. Leave out prior designs and implementation details."
          disabled={saving}
          value={request}
          onChange={(event) => {
            edit(event.target.value);
          }}
        />
        {error && <Alert severity="error">{String(error)}</Alert>}
        <footer>
          {saving && <Loading label={runLabels.start} inline />}
          <Button disabled={saving} onClick={close}>
            Cancel
          </Button>
          <Button type="submit" variant="contained" disabled={!ready}>
            Start new run
          </Button>
        </footer>
      </form>
    </Modal>
  );
}

const Modal = styled.dialog`
  width: min(480px, 94vw);
  max-height: 92dvh;
  margin: auto;
  padding: 20px;
  color: var(--ink);
  background: var(--surface);
  border: 1px solid var(--line);
  border-radius: 12px;
  box-shadow: 0 18px 70px #0003;
  &::backdrop {
    background: #0a162e66;
  }
  form {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 16px;
  }
  h2 {
    font-size: 17px;
    margin-bottom: 4px;
  }
  p {
    color: var(--soft);
  }
  footer {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: 8px;
    flex-wrap: wrap;
  }
  [role='status'] {
    margin-right: auto;
  }
`;
