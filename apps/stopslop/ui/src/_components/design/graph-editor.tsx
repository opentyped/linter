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
import { type SubmitEvent, useState } from 'react';
import { Link, useNavigate } from 'react-router';

import { type KnowledgeView, manageGraph, updateKnowledge } from '@/api/http';
import { graphPath, ontologyPath } from '@/api/routes';
import { loadError } from '@/store/app';

import { ontologyName, validName } from './ontology';

export function nameError(view: KnowledgeView, name: string, revision = false) {
  if (!name) return '';
  if (!validName(name))
    return 'Start with a letter or digit. Use letters, digits, spaces, hyphens or underscores.';
  const names = revision
    ? view.graphs.find((graph) => graph.name === view.graph_name)?.versions
    : view.graphs.map((graph) => graph.name);
  if (names?.some((existing) => existing.toLowerCase() === name.toLowerCase())) {
    return revision ? 'That revision already exists.' : 'That graph already exists.';
  }
  return '';
}

type Props = {
  view: KnowledgeView;
  close: () => void;
  reload: () => void;
  initial?: string;
  editPurpose?: boolean;
};

type Draft = { name: string; ontology: string; purpose: string };

function initialDraft({ view, initial, editPurpose }: Props): Draft {
  const keys = Object.keys(view.ontologies);
  return {
    name: '',
    ontology: initial ?? (keys.length === 1 ? (keys[0] ?? '') : ''),
    purpose: editPurpose ? view.graph.purpose : '',
  };
}

type FieldsProps = {
  view: KnowledgeView;
  draft: Draft;
  update: (next: Draft) => void;
  busy: boolean;
  invalid: string;
};

function CreateFields({ view, draft, update, busy, invalid }: FieldsProps) {
  const keys = Object.keys(view.ontologies).sort();
  if (!keys.length) {
    return <Link to={ontologyPath()}>Create an ontology to use in this graph</Link>;
  }
  return (
    <>
      <TextField
        autoFocus
        required
        label="Graph name"
        value={draft.name}
        disabled={busy}
        slotProps={{ htmlInput: { maxLength: 64 } }}
        onChange={(event) => {
          update({ ...draft, name: event.target.value });
        }}
        error={!!invalid}
        helperText={invalid}
      />
      <TextField
        select
        required
        label="Ontology"
        value={keys.includes(draft.ontology) ? draft.ontology : ''}
        disabled={busy}
        helperText={
          view.ontologies[draft.ontology]?.description ??
          'Choose the types and relationships for this graph.'
        }
        onChange={(event) => {
          update({ ...draft, ontology: event.target.value });
        }}
      >
        {keys.map((key) => (
          <MenuItem key={key} value={key}>
            {ontologyName(key)}
          </MenuItem>
        ))}
      </TextField>
    </>
  );
}

function useGraphForm(props: Props) {
  const { view, close, reload, editPurpose } = props;
  const [draft, setDraft] = useState(() => initialDraft(props));
  const [original] = useState(() => ({ graph: view.graph_name, revision: view.revision }));
  const [busy, saving] = useState(false);
  const [error, report] = useState('');
  const navigate = useNavigate();
  const { ontology } = draft;
  const name = draft.name.trim();
  const purpose = draft.purpose.trim();
  const invalid = nameError(view, name);
  const changed =
    editPurpose && (view.graph_name !== original.graph || view.revision !== original.revision);
  const valid = editPurpose
    ? !!original.graph && !view.version && !changed && purpose !== view.graph.purpose
    : !!name && !invalid && Object.hasOwn(view.ontologies, ontology);
  const ready = !busy && valid && !!purpose;

  function update(next: Draft) {
    setDraft(next);
    report('');
  }

  async function save() {
    if (!ready) return;
    saving(true);
    try {
      if (editPurpose) {
        await updateKnowledge({ ...original, purpose });
        close();
        reload();
      } else {
        const { graph } = await manageGraph({ action: 'create', name, ontology, purpose });
        close();
        void navigate(graphPath({ graph_name: graph }));
      }
    } catch (reason) {
      saving(false);
      report(loadError(reason));
    }
  }

  function submit(event: SubmitEvent) {
    event.preventDefault();
    void save();
  }

  const message = changed
    ? 'The graph changed. Reopen this dialog to edit its latest purpose.'
    : error;
  return { draft, update, invalid, busy, ready, submit, message };
}

export function GraphDialog(props: Props) {
  const { close, view, editPurpose } = props;
  const { draft, update, invalid, busy, ready, submit, message } = useGraphForm(props);
  return (
    <Dialog
      open
      fullWidth
      maxWidth="xs"
      onClose={busy ? undefined : close}
      aria-labelledby="graph-editor"
      slotProps={{ paper: { component: 'form', onSubmit: submit } }}
    >
      <DialogTitle id="graph-editor">{editPurpose ? 'Edit purpose' : 'New graph'}</DialogTitle>
      <DialogContent
        sx={{
          display: 'grid',
          gridTemplateColumns: 'minmax(0, 1fr)',
          gap: 2,
          '&&': { pt: 1 },
          overflowWrap: 'anywhere',
        }}
      >
        {!editPurpose && <CreateFields {...{ view, draft, update, busy, invalid }} />}
        <TextField
          required
          autoFocus={editPurpose}
          label="Purpose"
          placeholder="What question does this graph answer?"
          multiline
          minRows={2}
          maxRows={6}
          value={draft.purpose}
          disabled={busy}
          onChange={(event) => {
            update({ ...draft, purpose: event.target.value });
          }}
        />
        {message && <Alert severity="error">{message}</Alert>}
      </DialogContent>
      <DialogActions>
        <Button onClick={close} disabled={busy}>
          Cancel
        </Button>
        <Button variant="contained" type="submit" disabled={!ready} loading={busy}>
          {editPurpose ? 'Save purpose' : 'Create graph'}
        </Button>
      </DialogActions>
    </Dialog>
  );
}
