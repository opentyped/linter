import styled from '@emotion/styled';
import Add from '@mui/icons-material/Add';
import Expand from '@mui/icons-material/ExpandMoreRounded';
import History from '@mui/icons-material/History';
import Lock from '@mui/icons-material/LockOutlined';
import { Button, IconButton, Menu, MenuItem, Tab, Tabs } from '@mui/material';
import { useState } from 'react';
import { Link, useLocation } from 'react-router';

import type { KnowledgeView as View } from '@/api/http';
import { designPath, graphAt } from '@/api/routes';

import { Status } from '../status';

export function graphLabel(name: string) {
  return name === 'main' ? 'Main' : name;
}

type Props = { view: View; path: '/graph' | '/flows'; create?: () => void };

export function GraphStatus({
  path,
  error,
  reload,
}: Pick<Props, 'path'> & { error?: string; reload: () => void }) {
  const { graph_name, version } = graphAt(useLocation().search);
  const label = path === '/graph' ? 'Loading knowledge graph…' : 'Loading flows…';
  return (
    <div>
      <Status error={error} label={label} retry={reload} />
      {error && version && (
        <Button component={Link} to={designPath(path, { graph_name })}>
          Open working copy
        </Button>
      )}
      {error && graph_name !== 'main' && (
        <Button component={Link} to={path}>
          Back to Main
        </Button>
      )}
    </div>
  );
}

function Revisions({ view, path }: Props) {
  const { graph_name, version, graphs } = view;
  const versions = graphs.find(({ name }) => name === graph_name)?.versions ?? [];
  const [anchor, setAnchor] = useState<HTMLElement | null>(null);
  const close = () => {
    setAnchor(null);
  };
  return (
    <>
      <Button
        className="revisions"
        aria-label={version ? undefined : 'Revisions'}
        title={version ? 'Read-only revision · ' + version : 'Revisions'}
        aria-haspopup="menu"
        aria-expanded={!!anchor}
        color={version ? 'warning' : 'inherit'}
        startIcon={version ? <Lock /> : <History />}
        endIcon={<Expand />}
        onClick={(event) => {
          setAnchor(event.currentTarget);
        }}
      >
        {version ? (
          <>
            Read-only · <span className="revision-name">{version}</span>
          </>
        ) : (
          <span className="revision-label">Revisions</span>
        )}
      </Button>
      <Menu anchorEl={anchor} open={!!anchor} onClose={close}>
        <MenuItem
          component={Link}
          to={designPath(path, { graph_name })}
          selected={!version}
          onClick={close}
        >
          Working copy
        </MenuItem>
        {!versions.length && <MenuItem disabled>No saved revisions</MenuItem>}
        {versions.map((name) => (
          <MenuItem
            key={name}
            component={Link}
            to={designPath(path, { graph_name, version: name })}
            selected={version === name}
            onClick={close}
            sx={{ maxWidth: 'min(320px, 85vw)', whiteSpace: 'normal', overflowWrap: 'anywhere' }}
          >
            {name}
          </MenuItem>
        ))}
      </Menu>
    </>
  );
}

export function GraphTabs({ view, path, create }: Props) {
  return (
    <Switcher>
      <Tabs value={view.graph_name} variant="scrollable" aria-label="Knowledge graphs">
        {view.graphs.map(({ name }) => (
          <Tab
            key={name}
            component={Link}
            to={designPath(path, {
              graph_name: name,
              version: name === view.graph_name ? view.version : undefined,
            })}
            label={<span>{graphLabel(name)}</span>}
            title={graphLabel(name)}
            value={name}
          />
        ))}
      </Tabs>
      {create && (
        <IconButton title="New graph" aria-label="New graph" size="small" onClick={create}>
          <Add fontSize="small" />
        </IconButton>
      )}
      <Revisions {...{ view, path }} />
    </Switcher>
  );
}

const Switcher = styled.div`
  display: flex;
  align-items: center;
  min-width: 0;
  gap: 3px;
  .MuiTabs-root,
  .MuiTab-root {
    min-height: 34px;
    min-width: 0;
  }
  .MuiTabs-scrollButtons {
    width: 24px;
  }
  .MuiTab-root {
    padding: 6px 12px;
    color: var(--soft);
    max-width: min(174px, 35vw);
    &:hover {
      background: var(--plane);
    }
    &.Mui-selected {
      color: var(--accent);
      background: var(--selected);
      border-radius: 6px 6px 0 0;
    }
  }
  .MuiTab-root span,
  .revision-name {
    display: block;
    max-width: 100%;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .revisions {
    white-space: nowrap;
    flex: none;
    padding-inline: 8px;
    gap: 3px;
    margin-left: 4px;
    .MuiButton-icon {
      margin: 0;
    }
  }
  .revision-name {
    max-width: min(12vw, 130px);
  }
  @container (max-width: 490px) {
    .revisions:has(.revision-label) {
      min-width: 0;
      padding-inline: 5px;
      .revision-label,
      .MuiButton-endIcon {
        display: none;
      }
    }
  }
`;
