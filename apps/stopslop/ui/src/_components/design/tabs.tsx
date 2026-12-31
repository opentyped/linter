import styled from '@emotion/styled';
import Add from '@mui/icons-material/Add';
import Expand from '@mui/icons-material/ExpandMoreRounded';
import History from '@mui/icons-material/History';
import Lock from '@mui/icons-material/LockOutlined';
import Refresh from '@mui/icons-material/Refresh';
import { Button, IconButton, Menu, MenuItem, Tab, Tabs } from '@mui/material';
import { Link, useLocation } from 'react-router';

import type { KnowledgeView as View } from '@/api/http';
import { graphAt, graphPath, ontologyPath } from '@/api/routes';

import { useMenu } from '../popup';
import { scrollable, Status } from '../status';
import { ontologyName } from './ontology';

type StatusProps = {
  path: '/graph' | '/ontology';
  error?: string;
  reload: () => void;
};

export function GraphStatus({ path, error, reload }: StatusProps) {
  const { graph_name, version } = graphAt(useLocation().search);
  const label = path === '/graph' ? 'Loading knowledge graph…' : 'Loading ontologies…';
  return (
    <div>
      <Status error={error} label={label} retry={reload} />
      {error && path === '/graph' && graph_name && version && (
        <Button component={Link} to={graphPath({ graph_name })}>
          Open working copy
        </Button>
      )}
      {error && path === '/graph' && graph_name && (
        <Button component={Link} to={path}>
          All graphs
        </Button>
      )}
    </div>
  );
}

export function Revisions({ view }: { view: View }) {
  const { graph_name, version, graphs } = view;
  const versions = graphs.find(({ name }) => name === graph_name)?.versions ?? [];
  const { button, menu, close } = useMenu();
  return (
    <>
      <Button
        className="revisions"
        aria-label={version ? undefined : 'Revisions'}
        title={version ? 'Read-only revision · ' + version : 'Revisions'}
        {...button}
        color={version ? 'warning' : 'inherit'}
        startIcon={version ? <Lock /> : <History />}
        endIcon={<Expand />}
      >
        {version ? (
          <>
            Read-only · <span className="revision-name">{version}</span>
          </>
        ) : (
          <span className="revision-label">Revisions</span>
        )}
      </Button>
      <Menu {...menu}>
        <MenuItem
          component={Link}
          to={graphPath({ graph_name })}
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
            to={graphPath({ graph_name, version: name })}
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

function revealActiveTab(strip: HTMLDivElement | null) {
  if (!strip) return;
  const observer = new ResizeObserver(() => {
    const current = strip.querySelector('[aria-selected="true"]');
    current?.scrollIntoView({ block: 'nearest', inline: 'nearest' });
  });
  observer.observe(strip);
  return () => {
    observer.disconnect();
  };
}

const scrolling = {
  variant: scrollable,
  slotProps: { scroller: { ref: revealActiveTab } },
  scrollButtons: 'auto',
  allowScrollButtonsMobile: true,
} as const;

type OntologyTabsProps = {
  view: View;
  name: string;
  keys: string[];
  busy: boolean;
  reload: () => void;
  create: () => void;
};

export function OntologyTabs({ view, name, keys, busy, create, reload }: OntologyTabsProps) {
  return (
    <DesignTabs aria-label="Ontology navigation">
      <Tabs {...scrolling} value={name || false} aria-label="Ontologies">
        {keys.map((key) => (
          <Tab
            key={key}
            value={key}
            disabled={!name || busy}
            component={Link}
            to={ontologyPath(key)}
            label={<span>{ontologyName(key)}</span>}
            title={view.ontologies[key]?.description}
          />
        ))}
      </Tabs>
      <Button
        title="New ontology"
        aria-label="New ontology"
        startIcon={<Add />}
        disabled={!name || busy}
        onClick={create}
      >
        <span>New ontology</span>
      </Button>
      <IconButton
        className="refresh"
        title="Refresh ontologies"
        disabled={busy}
        size="small"
        onClick={reload}
      >
        <Refresh fontSize="small" />
      </IconButton>
    </DesignTabs>
  );
}

export function GraphTabs({ view, create }: { view: View; create: () => void }) {
  return (
    <DesignTabs aria-label="Graph navigation">
      <Tabs value={view.graph_name || false} {...scrolling} aria-label="Graphs">
        {view.graphs.map(({ name, purpose, ontology }) => (
          <Tab
            key={name}
            value={name}
            component={Link}
            to={graphPath(name === view.graph_name ? view : { graph_name: name })}
            label={<span>{name}</span>}
            title={[name, ontology, purpose].join(' · ')}
          />
        ))}
      </Tabs>
      <Button title="New graph" aria-label="New graph" startIcon={<Add />} onClick={create}>
        <span>New graph</span>
      </Button>
    </DesignTabs>
  );
}

const DesignTabs = styled.nav`
  display: flex;
  align-items: center;
  flex: 1;
  min-width: 0;
  gap: 4px;
  > button {
    flex: none;
    white-space: nowrap;
  }
  .MuiTabs-root {
    min-width: 0;
  }
  .MuiTabs-root,
  .MuiTab-root {
    min-height: 37px;
  }
  .MuiTabs-scrollButtons {
    width: 23px;
  }
  .MuiTab-root {
    white-space: nowrap;
    min-width: 0;
    max-width: min(280px, 52vw);
    span {
      text-overflow: ellipsis;
      overflow: hidden;
      max-width: 100%;
    }
    padding: 6px 13px;
    color: var(--soft);
    border-right: 1px solid var(--line);
    &:hover {
      background: var(--plane);
    }
    &.Mui-selected {
      background: var(--selected);
      color: var(--accent);
    }
  }
  @container (max-width:600px) {
    > button {
      min-width: 0;
      padding: 5px;
      .MuiButton-icon {
        margin: 0;
      }
      > span:not(.MuiButton-startIcon) {
        display: none;
      }
    }
  }
`;
