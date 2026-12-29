import styled from '@emotion/styled';
import { Button, Dialog, DialogActions, DialogContent, DialogTitle } from '@mui/material';
import { useState } from 'react';

import { PathInput } from '@/_components/path';
import { directoryIssue, directoryName } from '@/_components/path/model';
import { runLink } from '@/api/routes';

import { associationIssue, type Catalog, type Draft, type Template } from '../model';
import { Chips } from '../styles';
import { LinkedPaths, useLinks } from './files';
import { RunPicker } from './workflow';

type Props = {
  draft: Draft;
  catalog: Catalog;
  template: Template;
  linked: boolean;
  changed: string[];
  busy: boolean;
  edit: (patch: Partial<Draft>) => void;
};

export function Overview({ draft, folders }: { draft: Draft; folders: string[] }) {
  return (
    <Summary>
      <span>Directory</span>
      <strong>
        {directoryName(draft.location, draft.location !== '.' && !folders.includes(draft.location))}
      </strong>
      <span>Depends on</span>
      {draft.folders.length || draft.files.length ? (
        <Chips>
          {draft.folders.map((path) => (
            <code key={'dir:' + path}>{directoryName(path, !folders.includes(path))}</code>
          ))}
          {draft.files.map((path) => (
            <code key={path}>{path}</code>
          ))}
        </Chips>
      ) : (
        <span>None</span>
      )}
      {draft.workflow_id && (
        <>
          <span>Workflow</span>
          <a href={runLink(draft.workflow_id)}>Run #{draft.workflow_id}</a>
        </>
      )}
    </Summary>
  );
}

export function Dependencies(props: Props) {
  const [open, setOpen] = useState(false);
  return (
    <Row>
      <Overview draft={props.draft} folders={props.catalog.folders} />
      <button
        type="button"
        className="docs-btn"
        disabled={props.busy}
        onClick={() => {
          setOpen(true);
        }}
        aria-haspopup="dialog"
      >
        Edit links
      </button>
      {open && (
        <Picker
          {...props}
          close={() => {
            setOpen(false);
          }}
        />
      )}
    </Row>
  );
}

function Picker({
  draft,
  catalog,
  template,
  linked,
  changed,
  busy,
  edit,
  close,
}: Props & { close: () => void }) {
  const [location, move] = useState(draft.location);
  const dirs = useLinks(draft.folders, template.folder_allowed ? 100 : 0, catalog.folders);
  const sources = useLinks(draft.files, template.max_files);
  const folders = dirs.paths;
  const files = sources.paths;
  const [run, setRun] = useState(draft.workflow_id);
  const options = catalog.folders.includes('.') ? catalog.folders : ['.', ...catalog.folders];
  const locationIssue = directoryIssue(location, options);
  const issue =
    dirs.value || sources.value
      ? 'Add or clear the entered path before applying.'
      : associationIssue({ ...draft, location, folders, files }, template, catalog);
  return (
    <Dialog
      open
      disablePortal
      fullWidth
      maxWidth="sm"
      onClose={close}
      aria-labelledby="links-heading"
    >
      <DialogTitle id="links-heading">Document links</DialogTitle>
      <DialogContent>
        <Fields>
          <PathInput
            required
            label="Directory"
            kind="directory"
            folders={options}
            value={location}
            onChange={move}
            issue={locationIssue}
            validate={(path) => directoryIssue(path, options)}
          />
          <RunPicker {...{ run, setRun, linked }} />
          <b>Depends on {template.min_files === 0 && <small>Optional</small>}</b>
          {(template.folder_allowed || folders.length > 0) && (
            <LinkedPaths links={dirs} changed={changed} />
          )}
          <LinkedPaths links={sources} changed={changed} />
          {!locationIssue && issue && <span role="status">{issue}</span>}
        </Fields>
      </DialogContent>
      <DialogActions>
        <Button onClick={close}>Cancel</Button>
        <Button
          variant="contained"
          disabled={busy || !!locationIssue || !!issue}
          onClick={() => {
            edit({ location, folders, files, workflow_id: run });
            close();
          }}
        >
          Apply
        </Button>
      </DialogActions>
    </Dialog>
  );
}

const Summary = styled.div`
  flex: 1;
  min-width: 0;
  display: grid;
  grid-template-columns: auto minmax(0, 1fr);
  gap: 6px 14px;
  align-items: center;
  font-size: 13px;
  overflow-wrap: anywhere;
  > span {
    color: var(--soft);
  }
  code {
    border-radius: 5px;
  }
`;
const Fields = styled.div`
  display: grid;
  grid-template-columns: minmax(0, 1fr);
  gap: 16px;
  padding-top: 8px;
  font-size: 13px;
  b small {
    font-weight: 400;
    color: var(--soft);
    margin-left: 6px;
  }
  .docs-files {
    min-width: 0;
  }
`;

const Row = styled.div`
  display: flex;
  align-items: center;
  gap: 12px;
`;
