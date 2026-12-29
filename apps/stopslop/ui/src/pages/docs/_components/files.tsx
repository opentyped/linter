import styled from '@emotion/styled';
import Add from '@mui/icons-material/Add';
import Close from '@mui/icons-material/Close';
import Button from '@mui/material/Button';
import { useState } from 'react';

import { PathInput } from '@/_components/path';
import { directoryIssue, directoryName, trackedIssue } from '@/_components/path/model';

import { Chips } from '../styles';

export function useLinks(initial: string[], max: number, folders?: string[]) {
  const [paths, setPaths] = useState(initial);
  const [value, edit] = useState('');

  function validate(path: string) {
    if (paths.includes(path)) return 'Already linked.';
    return folders ? directoryIssue(path, folders) : trackedIssue(path, 'file');
  }

  function add(path: string) {
    if (paths.length >= max || validate(path)) return;
    setPaths([...paths, path]);
    edit('');
  }

  function remove(path: string) {
    setPaths(paths.filter((item) => item !== path));
  }

  return { paths, value, edit, validate, add, remove, folders, max };
}

type Links = ReturnType<typeof useLinks>;

export function LinkedPaths({ links, changed }: { links: Links; changed: string[] }) {
  const { paths, value, edit, validate, add, remove, folders, max } = links;
  if (!paths.length && (!max || folders?.length === 0)) return null;
  return (
    <div className="docs-files">
      {paths.length < max && (
        <Entry
          onSubmit={(event) => {
            event.preventDefault();
            add(value);
          }}
        >
          <PathInput
            {...{ value, validate, folders }}
            kind={folders ? 'directory' : 'file'}
            onChange={edit}
            onPick={({ path }) => {
              add(path);
            }}
          />
          <Button type="submit" disabled={!value || !!validate(value)} startIcon={<Add />}>
            Add
          </Button>
        </Entry>
      )}
      <Chips>
        {paths.map((path) => {
          const missing = !!folders && !folders.includes(path);
          return (
            <button
              type="button"
              key={path}
              className="docs-btn"
              aria-label={'Remove ' + path}
              title={'Remove ' + path}
              onClick={() => {
                remove(path);
              }}
            >
              <span data-changed={missing || changed.includes(path)}>
                {folders ? directoryName(path, missing) : path}
              </span>
              <Close fontSize="inherit" />
            </button>
          );
        })}
      </Chips>
    </div>
  );
}

const Entry = styled.form`
  display: grid;
  grid-template-columns: minmax(0, 1fr) auto;
  align-items: start;
  gap: 8px;
  > button {
    min-height: 38px;
  }
`;
