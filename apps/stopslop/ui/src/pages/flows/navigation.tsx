import styled from '@emotion/styled';
import Expand from '@mui/icons-material/ExpandMoreRounded';
import Info from '@mui/icons-material/InfoOutlined';
import {
  Button,
  Dialog,
  DialogActions,
  DialogContent,
  DialogTitle,
  IconButton,
  MenuItem,
  Select,
} from '@mui/material';
import { useState } from 'react';
import { Link, useNavigate } from 'react-router';

import type { FlowLibrary } from '@/api/http';
import { documentLink, flowPath, graphPath } from '@/api/routes';

import type { FlowView } from './layout';

export type FlowSelection = { view: FlowView; flows: FlowLibrary['flows'] };

export function Browse() {
  return (
    <Button component={Link} to={flowPath()}>
      Browse all flows
    </Button>
  );
}

function GraphLinks({ graphs }: { graphs: string[] }) {
  return (
    <Graphs>
      {graphs.length === 1 ? 'Graph' : 'Graphs'}
      {graphs.map((graph) => (
        <Link key={graph} to={graphPath({ graph_name: graph })}>
          {graph}
        </Link>
      ))}
    </Graphs>
  );
}

export function FlowIndex({ name, flows }: { name: string; flows: FlowLibrary['flows'] }) {
  if (name)
    return (
      <Empty>
        <strong>The flow “{name}” is unavailable.</strong>
        <Browse />
      </Empty>
    );
  if (!flows.length)
    return (
      <Empty>
        <strong>No flows yet</strong>
        <p>A flow connects steps to nodes in one or more knowledge graphs.</p>
      </Empty>
    );
  return (
    <List aria-label="Flows">
      {flows.map(({ name, description, graphs }) => (
        <article key={name}>
          <Link to={flowPath(name)}>
            <strong>{name}</strong>
            <span>{description}</span>
          </Link>
          <GraphLinks graphs={graphs} />
        </article>
      ))}
    </List>
  );
}

export function FlowPicker({ view, flows }: FlowSelection) {
  const { name, definition, source } = view;
  const navigate = useNavigate();
  const [detailsOpen, setDetailsOpen] = useState(false);
  const close = () => {
    setDetailsOpen(false);
  };
  const graphs = flows.find((item) => item.name === name)?.graphs;
  return (
    <Picker className="picker">
      <span id="flow-picker" hidden>
        Flow
      </span>
      <Select
        variant="standard"
        disableUnderline
        value={name}
        SelectDisplayProps={{ title: name }}
        IconComponent={Expand}
        labelId="flow-picker"
        onChange={(event) => {
          void navigate(flowPath(event.target.value));
        }}
      >
        <MenuItem value="">Browse all flows</MenuItem>
        {flows.map((flow) => (
          <MenuItem value={flow.name} key={flow.name}>
            {flow.name}
          </MenuItem>
        ))}
      </Select>
      <IconButton
        title="Flow details"
        size="small"
        onClick={() => {
          setDetailsOpen(true);
        }}
      >
        <Info fontSize="small" />
      </IconButton>
      <Dialog open={detailsOpen} onClose={close} aria-labelledby="flow-title">
        <DialogTitle id="flow-title" sx={{ overflowWrap: 'anywhere' }}>
          {name}
        </DialogTitle>
        <Details>
          <p>{definition.description}</p>
          {graphs && <GraphLinks graphs={graphs} />}
          <strong>Procedure source</strong>
          <blockquote>{source.quote}</blockquote>
          <a href={documentLink(source.document)}>{source.document}</a>
        </Details>
        <DialogActions>
          <Button onClick={close}>Close</Button>
        </DialogActions>
      </Dialog>
    </Picker>
  );
}

const Picker = styled.div`
  display: flex;
  align-items: center;
  min-width: 0;
  .MuiInputBase-root {
    font-size: 14px;
    color: var(--ink);
    font-weight: 650;
    min-width: 0;
  }
`;

const Empty = styled.div`
  display: grid;
  place-content: center;
  text-align: center;
  padding: 20px;
  overflow-wrap: anywhere;
  gap: 6px;
  color: var(--soft);
  strong {
    color: var(--ink);
    font-size: 15px;
  }
  p {
    max-width: 38ch;
  }
`;

const List = styled.section`
  overflow: auto;
  background: var(--surface);
  article {
    display: grid;
    grid-template-columns: minmax(0, 1fr) fit-content(30%);
    gap: 6px 16px;
    padding: 14px 20px;
    border-bottom: 1px solid var(--line);
    overflow-wrap: anywhere;
  }
  article > a:first-child {
    display: grid;
    gap: 3px;
    color: var(--soft);
    text-decoration: none;
    strong {
      font-size: 14px;
      color: var(--ink);
    }
    &:hover strong {
      color: var(--accent);
    }
  }
  @container (max-width: 560px) {
    article {
      grid-template-columns: minmax(0, 1fr);
      padding: 12px;
    }
  }
`;

const Graphs = styled.div`
  display: flex;
  flex-wrap: wrap;
  gap: 4px 9px;
  color: var(--soft);
  font-size: 12px;
  a {
    color: var(--accent);
    text-decoration: none;
  }
  a:hover {
    text-decoration: underline;
  }
`;

const Details = styled(DialogContent)`
  display: grid;
  gap: 10px;
  overflow-wrap: anywhere;
  blockquote {
    border-left: 2px solid var(--line);
    padding-left: 12px;
    white-space: pre-wrap;
  }
  a {
    color: var(--accent);
  }
`;
