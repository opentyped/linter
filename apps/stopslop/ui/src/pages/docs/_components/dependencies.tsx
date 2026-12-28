import styled from '@emotion/styled';
import {
  Autocomplete,
  Button,
  Dialog,
  DialogActions,
  DialogContent,
  DialogTitle,
  TextField,
} from '@mui/material';
import { useState } from 'react';

import { associationIssue, type Catalog, type Draft, type Template } from '../model';
import { Chips } from '../styles';
import { Files } from './files';

type Props = {
  draft: Draft;
  catalog: Catalog;
  template: Template;
  changed: string[];
  busy: boolean;
  edit: (patch: Partial<Draft>) => void;
};

function directory(path: string) {
  return path === '.' ? 'Repository root' : path + '/';
}

export function Overview({ draft, folders }: { draft: Draft; folders: string[] }) {
  const name = (path: string) =>
    path === '.' || folders.includes(path) ? directory(path) : 'Missing · ' + directory(path);
  return (
    <Summary>
      <span>Directory</span>
      <strong>{name(draft.location)}</strong>
      <span>Depends on</span>
      {draft.folders.length || draft.files.length ? (
        <Chips>
          {draft.folders.map((path) => (
            <code key={'dir:' + path}>{name(path)}</code>
          ))}
          {draft.files.map((path) => (
            <code key={path}>{path}</code>
          ))}
        </Chips>
      ) : (
        <span>None</span>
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
  changed,
  busy,
  edit,
  close,
}: Props & { close: () => void }) {
  const [location, move] = useState(draft.location);
  const [folders, setFolders] = useState(draft.folders);
  const [files, setFiles] = useState(draft.files);
  const options = catalog.folders.includes('.') ? catalog.folders : ['.', ...catalog.folders];
  const issue = associationIssue({ ...draft, location, folders, files }, template, catalog);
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
          <Location {...{ location, options, move }} />
          <b>Depends on {template.min_files === 0 && <small>Optional</small>}</b>
          {template.folder_allowed && (
            <Autocomplete
              multiple
              filterSelectedOptions
              size="small"
              options={catalog.folders}
              getOptionLabel={directory}
              value={folders}
              onChange={(_, values) => {
                setFolders(values);
              }}
              renderInput={(params) => (
                <TextField
                  {...params}
                  label="Directories"
                  placeholder={folders.length ? undefined : 'Search directories'}
                />
              )}
            />
          )}
          <Files files={files} max={template.max_files} changed={changed} update={setFiles} />
          {issue && <span role="status">{issue}</span>}
        </Fields>
      </DialogContent>
      <DialogActions>
        <Button onClick={close}>Cancel</Button>
        <Button
          variant="contained"
          disabled={busy || !!issue}
          onClick={() => {
            edit({ location, folders, files });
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
  gap: 16px;
  padding-top: 8px;
  font-size: 13px;
  small {
    font-weight: 400;
    color: var(--soft);
    margin-left: 6px;
  }
  .docs-files {
    min-width: 0;
  }
`;

function Location({
  location,
  options,
  move,
}: {
  location: string;
  options: string[];
  move: (value: string) => void;
}) {
  return (
    <Autocomplete
      disableClearable
      size="small"
      options={options}
      getOptionLabel={directory}
      value={location}
      onChange={(_, value) => {
        move(value);
      }}
      renderInput={(params) => (
        <TextField {...params} required label="Directory" error={!options.includes(location)} />
      )}
    />
  );
}

const Row = styled.div`
  display: flex;
  align-items: center;
  gap: 12px;
`;
