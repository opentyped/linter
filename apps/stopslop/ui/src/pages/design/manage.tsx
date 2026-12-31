import Copy from '@mui/icons-material/ContentCopyOutlined';
import Restore from '@mui/icons-material/Restore';
import Save from '@mui/icons-material/SaveOutlined';
import {
  Alert,
  Button,
  Dialog,
  DialogActions,
  DialogContent,
  DialogContentText,
  DialogTitle,
  Snackbar,
  TextField,
} from '@mui/material';
import { useState } from 'react';
import { useNavigate } from 'react-router';

import { nameError } from '@/_components/design/graph-editor';
import { Revisions } from '@/_components/design/tabs';
import { manageGraph } from '@/api/http';
import { graphPath } from '@/api/routes';
import { loadError } from '@/store/app';

import { graphFile, refreshGraph, type View } from './model';

type Action = Exclude<Parameters<typeof manageGraph>[0]['action'], 'create'>;
type Receipt = Awaited<ReturnType<typeof manageGraph>>;
type Props = { view: View; reload: () => void };

const titles = {
  copy: 'Copy graph',
  save_revision: 'Save revision',
  restore: 'Restore revision',
};

function apply(action: Action, view: View, name: string) {
  const { graph_name: graph, revision, version } = view;
  if (!graph) throw new Error('Select a graph first.');
  switch (action) {
    case 'copy':
      return manageGraph({ action, name, graph, version: version ?? undefined, revision });
    case 'save_revision':
      if (version) throw new Error('Only the working copy can be saved.');
      return manageGraph({ action, name, graph, revision });
    case 'restore':
      if (!version) throw new Error('Select a revision to restore.');
      return manageGraph({ action, graph, version, revision, head_revision: view.head_revision });
  }
}

type DialogProps = Props & {
  action: Action;
  close: () => void;
  done: (result: Receipt) => void;
};

function Fields({
  action,
  view,
  value,
  edit,
  busy,
  invalid,
}: Pick<DialogProps, 'action' | 'view'> & {
  value: string;
  edit: (value: string) => void;
  busy: boolean;
  invalid: string;
}) {
  const name = value.trim();
  const graph = view.graph_name;
  const revision = action === 'save_revision';
  const restore = action === 'restore';
  return (
    <>
      {restore && (
        <DialogContentText>
          Replace the working copy of <strong>{graph}</strong> with <strong>{view.version}</strong>?
          Changes outside saved revisions will be lost.
        </DialogContentText>
      )}
      {revision && (
        <DialogContentText>
          Compressed YAML · <code>{graphFile(view.graph_name, name || 'revision')}</code>
        </DialogContentText>
      )}
      {action === 'copy' && (
        <DialogContentText>
          Copy {graph} · {view.version ?? 'Working copy'}. Flows will still point to the original
          graph.
        </DialogContentText>
      )}
      {!restore && (
        <TextField
          autoFocus
          fullWidth
          required
          margin="normal"
          label={revision ? 'Revision name' : 'Graph name'}
          disabled={busy}
          value={value}
          slotProps={{ htmlInput: { maxLength: 64 } }}
          onChange={(event) => {
            edit(event.target.value);
          }}
          error={!!invalid}
          helperText={invalid}
        />
      )}
    </>
  );
}

function RevisionDialog({ action, view, close, done, reload }: DialogProps) {
  const [original] = useState(view);
  const [value, edit] = useState('');
  const [error, report] = useState('');
  const [busy, saving] = useState(false);
  const name = value.trim();
  const restore = action === 'restore';
  const invalid = nameError(view, name, action === 'save_revision');
  const ready = !busy && (restore || (!!name && !invalid));

  async function submit() {
    if (!ready) return;
    saving(true);
    report('');
    try {
      done(await apply(action, original, name));
    } catch (reason) {
      saving(false);
      report(loadError(reason));
    }
  }

  return (
    <Dialog
      open
      fullWidth
      maxWidth="xs"
      onClose={busy ? undefined : close}
      aria-labelledby="graph-action"
    >
      <form
        onSubmit={(event) => {
          event.preventDefault();
          void submit();
        }}
      >
        <DialogTitle id="graph-action">
          {titles[action]}
          {restore && '?'}
        </DialogTitle>
        <DialogContent sx={{ overflowWrap: 'anywhere' }}>
          <Fields {...{ action, view, value, edit, busy, invalid }} />
          {error && (
            <Alert severity="error" action={<Button onClick={reload}>{refreshGraph}</Button>}>
              {error}
            </Alert>
          )}
        </DialogContent>
        <DialogActions>
          <Button disabled={busy} onClick={close}>
            Cancel
          </Button>
          <Button
            type="submit"
            variant="contained"
            loading={busy}
            disabled={!ready}
            color={restore ? 'error' : 'primary'}
          >
            {titles[action]}
          </Button>
        </DialogActions>
      </form>
    </Dialog>
  );
}

export function GraphControls({ view, reload }: Props) {
  const [action, open] = useState<Action>();
  const [notice, notify] = useState('');
  const navigate = useNavigate();
  const close = () => {
    open(undefined);
  };

  function done({ graph, version, bytes, compressed_bytes }: Receipt) {
    close();
    if (action !== 'save_revision') {
      void navigate(graphPath({ graph_name: graph }));
      return;
    }
    const size =
      compressed_bytes == null
        ? ''
        : ` · ${bytes.toLocaleString()} → ${compressed_bytes.toLocaleString()} bytes`;
    notify('Saved ' + (version ?? 'revision') + size);
    reload();
  }

  return (
    <>
      <Revisions view={view} />
      <Button
        title="Copy graph"
        aria-label="Copy graph"
        disabled={view.revision === 'new'}
        startIcon={<Copy />}
        onClick={() => {
          open('copy');
        }}
      >
        <span>Copy</span>
      </Button>
      <Button
        title={view.version ? 'Restore revision' : 'Save compressed revision'}
        aria-label={view.version ? 'Restore revision' : 'Save revision'}
        disabled={view.revision === 'new'}
        startIcon={view.version ? <Restore /> : <Save />}
        onClick={() => {
          open(view.version ? 'restore' : 'save_revision');
        }}
      >
        <span>{view.version ? 'Restore' : 'Save revision'}</span>
      </Button>
      {action && (
        <RevisionDialog
          {...{ action, view, close, done }}
          reload={() => {
            close();
            reload();
          }}
        />
      )}
      <Snackbar
        open={!!notice}
        message={notice}
        autoHideDuration={4500}
        onClose={() => {
          notify('');
        }}
      />
    </>
  );
}
