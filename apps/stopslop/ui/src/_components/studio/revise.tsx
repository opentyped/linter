import {
  Alert,
  Button,
  Dialog,
  DialogActions,
  DialogContent,
  DialogTitle,
  MenuItem,
  TextField,
} from '@mui/material';
import { useState } from 'react';

import { listRuns, startRun } from '@/api/http';
import { draftGuard } from '@/route';

import { DialogButton } from './dialog-button';
import { useRead, useRunAction } from './history';
import type { Run } from './model';
import { Stack } from './runs/styles';
import { Actions } from './styles';
import { requestLabel } from './workflow';

type Props = { name: string; select: (id: number) => void; previous?: Run };

function Resume({ name, select }: Props) {
  const { data, error } = useRead(listRuns, 0);
  const open = data?.filter(
    (row) => row.name === name && ['active', 'review'].includes(row.status),
  );
  if (error) return <Alert severity="warning">Could not load previous runs. {error}</Alert>;
  if (!open?.length) return null;
  return (
    <details>
      <summary>Resume an existing run ({open.length})</summary>
      {open.map((row) => (
        <Actions key={row.id}>
          <Button
            onClick={() => {
              select(row.id);
            }}
          >
            Resume #{row.id}
          </Button>
          <span>
            {row.mode} · {row.stage} · {row.status}
          </span>
          <small>{row.request}</small>
        </Actions>
      ))}
    </details>
  );
}

const descriptions: Record<string, string> = {
  full: 'Complete every stage. Review the final changes before applying them.',
  plan: 'Stop before the first approval or write. Planning is read-only.',
  review: 'Review the architecture through the assessment stage without applying changes.',
};

function Mode({
  name,
  mode,
  choose,
}: {
  name: string;
  mode: string;
  choose: (mode: string) => void;
}) {
  return (
    <TextField
      select
      label="Mode"
      value={mode}
      onChange={(event) => {
        choose(event.target.value);
      }}
      helperText={descriptions[mode]}
    >
      <MenuItem value="full">Full</MenuItem>
      <MenuItem value="plan">Plan</MenuItem>
      {name === 'refactor' && <MenuItem value="review">Review</MenuItem>}
    </TextField>
  );
}

type RequestProps = Props & { title: string; close: () => void };

function Request({ name, previous, select, title, close }: RequestProps) {
  const [mode, choose] = useState(previous?.mode ?? 'full');
  const initial = previous?.request ?? '';
  const [request, edit] = useState(initial);
  const { busy, error, submit } = useRunAction((run) => {
    select(run.id);
    close();
  });
  const dirty = request !== initial;
  const ready = !!request.trim() && dirty;

  function dismiss(resume?: number) {
    if (busy || !draftGuard.canLeave(dirty)) return;
    if (resume !== undefined) select(resume);
    close();
  }

  const cancel = () => {
    dismiss();
  };
  const start = () => startRun({ name, mode, request, previous_run: previous?.id });
  return (
    <Dialog open fullWidth onClose={cancel}>
      <draftGuard.UnsavedChanges dirty={dirty} saving={busy} />
      <DialogTitle>
        {title} · {name}
      </DialogTitle>
      <DialogContent dividers>
        <Stack inert={busy}>
          {previous ? (
            <Alert severity="info">
              This starts a new {mode} run from the current project. Run #{previous.id} stays in
              history. Any pending work is superseded. Decisions and approvals must be made again.
            </Alert>
          ) : (
            <>
              <Resume name={name} select={dismiss} />
              <Mode {...{ name, mode, choose }} />
            </>
          )}
          <TextField
            label={previous ? 'Revised requirements' : requestLabel}
            required
            multiline
            minRows={3}
            maxRows={10}
            placeholder="Describe the outcome and any constraints."
            value={request}
            onChange={(event) => {
              edit(event.target.value);
            }}
          />
          <small>
            Starting creates assignments. Give the instructions to agents in your external harness.
          </small>
          {error && <Alert severity="error">{error}</Alert>}
        </Stack>
      </DialogContent>
      <DialogActions>
        <Button onClick={cancel} disabled={busy}>
          Cancel
        </Button>
        <Button
          variant="contained"
          loading={busy}
          disabled={!ready}
          onClick={() => {
            void submit(start);
          }}
        >
          {previous ? 'Start revised run' : title}
        </Button>
      </DialogActions>
    </Dialog>
  );
}

export function RunRequest(props: Props) {
  const title = props.previous ? 'Revise requirements' : 'Start run';
  return (
    <DialogButton label={title} variant={props.previous ? 'text' : 'contained'}>
      {(close) => <Request {...props} title={title} close={close} />}
    </DialogButton>
  );
}
