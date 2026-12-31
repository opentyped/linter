import Add from '@mui/icons-material/Add';
import Folder from '@mui/icons-material/FolderOutlined';
import { Button, Menu, MenuItem } from '@mui/material';
import { useState } from 'react';

import { useMenu } from '@/_components/popup';

import type { View } from '../model';
import { ContainerEditor } from './editor';

export function useContainerEditor(view: View, reload: () => void) {
  const [name, choose] = useState<string>();
  const editContainer =
    view.version || !Object.keys(view.graph.entities).length ? undefined : choose;
  const close = () => {
    choose(undefined);
  };

  function saved() {
    close();
    reload();
  }

  const containerEditor = name !== undefined && editContainer && (
    <ContainerEditor {...{ name, view, close, saved }} />
  );
  return { editContainer, containerEditor };
}

type Props = { view: View; edit: (name: string) => void };

export function ContainerMenu({ view, edit }: Props) {
  const { button, menu, close } = useMenu();
  const names = Object.keys(view.graph.containers ?? {});

  function choose(name: string) {
    close();
    edit(name);
  }

  return (
    <>
      <Button {...button} title="Containers" aria-label="Containers" startIcon={<Folder />}>
        <span>Containers</span>
      </Button>
      <Menu {...menu}>
        {names.map((name) => (
          <MenuItem
            key={name}
            aria-label={'Edit ' + name}
            onClick={() => {
              choose(name);
            }}
          >
            {name}
          </MenuItem>
        ))}
        <MenuItem
          onClick={() => {
            choose('');
          }}
        >
          <Add fontSize="small" sx={{ mr: 0.75 }} />
          New container
        </MenuItem>
      </Menu>
    </>
  );
}
