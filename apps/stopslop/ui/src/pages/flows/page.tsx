import styled from '@emotion/styled';
import Expand from '@mui/icons-material/ExpandMoreRounded';
import Info from '@mui/icons-material/InfoOutlined';
import Refresh from '@mui/icons-material/Refresh';
import {
  Alert,
  Button,
  Dialog,
  DialogActions,
  DialogContent,
  DialogTitle,
  IconButton,
  MenuItem,
  Select,
} from '@mui/material';
import { type ReactNode, useMemo, useState } from 'react';
import { Link, useLocation, useNavigate } from 'react-router';

import { useKnowledge } from '@/_components/design/knowledge';
import { GraphStatus, GraphTabs } from '@/_components/design/tabs';
import { Status } from '@/_components/status';
import { type KnowledgeView, type Schema } from '@/api/http';
import { documentLink, flowPath, graphPath } from '@/api/routes';

import { arrange } from './layout';
import { FlowMap } from './map';
import { Simulation } from './simulation';
import { Inspector } from './step';
import { Timeline } from './trace';

type Props = {
  view: KnowledgeView;
  name: string;
  flow: Schema['Flow'];
  reload: () => void;
};

export function Flows({ detail }: { detail: string }) {
  const { view, error, reload, pending } = useKnowledge();
  if (!view) return <GraphStatus path="/flows" {...{ error, reload }} />;
  const flows = view.graph.flows ?? {};
  const name = detail || (Object.keys(flows)[0] ?? '');
  const flow = Object.hasOwn(flows, name) ? flows[name]?.definition : undefined;
  return (
    <Page aria-busy={pending}>
      {flow ? (
        <Explorer key={flowPath(view, name)} {...{ name, flow, view, reload, error }} />
      ) : (
        <>
          <Header {...{ view, reload, error }} />
          <Empty>
            <strong>{name ? `The flow “${name}” is unavailable.` : 'No flows yet'}</strong>
            <Button component={Link} to={name ? flowPath(view) : graphPath(view)}>
              {name ? 'View flows' : 'Open graph'}
            </Button>
          </Empty>
        </>
      )}
    </Page>
  );
}

function Header({
  view,
  reload,
  error,
  children,
}: Pick<Props, 'view' | 'reload'> & {
  error?: string;
  children?: ReactNode;
}) {
  return (
    <div>
      <Bar>
        <GraphTabs view={view} path="/flows" />
        <IconButton title="Refresh flows" size="small" onClick={reload}>
          <Refresh fontSize="small" />
        </IconButton>
        {children}
      </Bar>
      {error && <Status error={error} retry={reload} />}
    </div>
  );
}

function Picker({ name, flow, view }: Omit<Props, 'reload'>) {
  const navigate = useNavigate();
  const [info, show] = useState(false);
  const close = () => {
    show(false);
  };
  const source = view.graph.flows?.[name]?.source;
  return (
    <div className="picker">
      <span id="flow-picker" hidden>
        Flow
      </span>
      <Select
        variant="standard"
        disableUnderline
        value={name}
        IconComponent={Expand}
        labelId="flow-picker"
        onChange={(event) => {
          void navigate(flowPath(view, event.target.value));
        }}
      >
        {Object.keys(view.graph.flows ?? {}).map((item) => (
          <MenuItem value={item} key={item}>
            {item}
          </MenuItem>
        ))}
      </Select>
      <IconButton
        title="Flow details"
        size="small"
        onClick={() => {
          show(true);
        }}
      >
        <Info fontSize="small" />
      </IconButton>
      <Dialog open={info} onClose={close} aria-labelledby="flow-title">
        <DialogTitle id="flow-title">{name}</DialogTitle>
        <DialogContent>
          <p>{flow.description}</p>
          {source && (
            <p>
              “{source.quote}” <a href={documentLink(source.document)}>{source.document}</a>
            </p>
          )}
        </DialogContent>
        <DialogActions>
          <Button onClick={close}>Close</Button>
        </DialogActions>
      </Dialog>
    </div>
  );
}

function RunControls({
  name,
  view,
  flow,
  show,
}: Omit<Props, 'reload'> & {
  show: (trace?: Schema['FlowTrace']) => void;
}) {
  if (view.stale_flows.includes(name)) {
    return (
      <Alert severity="warning">
        The procedure document changed. Review the steps before simulating.
      </Alert>
    );
  }
  const pending = Object.values(view.graph.pending ?? {});
  const disputed = new Set(pending.flatMap((candidate) => candidate.conflicts));
  for (const [step, { assertion }] of Object.entries(flow.steps)) {
    const changed = view.stale.includes(assertion);
    if (changed || disputed.has(assertion)) {
      return (
        <Alert severity="warning">
          {changed ? 'The source changed.' : 'Two interpretations disagree.'} Review{' '}
          <Link to={graphPath(view, assertion)}>{step}</Link> before simulating.
        </Alert>
      );
    }
  }
  return <Simulation name={name} view={view} scenarios={flow.scenarios} show={show} />;
}

function visitIndex(step: string | null, state: unknown, trace?: Schema['FlowTrace']) {
  if (typeof state === 'number' && trace?.frames[state]?.step === step) return state;
  return trace?.frames.findIndex((frame) => frame.step === step) ?? -1;
}

function Explorer({ name, view, flow, reload, error }: Props & { error?: string }) {
  const location = useLocation();
  const state: unknown = location.state;
  const [run, setRun] = useState<{ revision: string; trace?: Schema['FlowTrace'] }>();
  const trace = run?.revision === view.revision ? run.trace : undefined;
  const chart = useMemo(() => arrange(flow), [flow]);
  const step = new URLSearchParams(location.search).get('step');
  const selected = chart.nodes.find((node) => node.id === step);
  const visit = visitIndex(step, state, trace);

  function show(trace?: Schema['FlowTrace']) {
    setRun({ revision: view.revision, trace });
  }

  return (
    <>
      <Header {...{ view, reload, error }}>
        <Picker {...{ name, view, flow }} />
        <div className="simulation">
          <RunControls {...{ name, view, flow, show }} />
          {step && !selected && (
            <Alert
              severity="warning"
              action={
                <Button component={Link} to={flowPath(view, name)}>
                  Dismiss
                </Button>
              }
            >
              This flow has no step named “{step}”.
            </Alert>
          )}
        </div>
      </Header>
      <Workspace>
        <FlowMap {...{ chart, name, view, selected, trace, visit }} />
        {trace && (
          <Timeline
            {...{ name, view, trace, visit }}
            clear={() => {
              show();
            }}
          />
        )}
        {selected && (
          <Inspector key={selected.id} {...{ name, view, flow, selected, trace, visit, reload }} />
        )}
      </Workspace>
    </>
  );
}

const Page = styled.main`
  display: grid;
  height: 100%;
  grid-template-rows: auto minmax(0, 1fr);
  grid-template-columns: minmax(0, 1fr);
  container-type: inline-size;
  :focus-visible:not(input) {
    outline: 2px solid var(--focus);
    outline-offset: -2px;
  }
`;

const Bar = styled.header`
  display: flex;
  align-items: center;
  background: var(--surface);
  border-bottom: 1px solid var(--line);
  padding: 5px 12px;
  gap: 5px;
  .picker {
    margin-left: auto;
    display: flex;
    align-items: center;
    min-width: 0;
  }
  .picker .MuiInputBase-root {
    font-size: 14px;
    color: var(--ink);
    font-weight: 650;
    min-width: 0;
  }
  .simulation {
    flex: none;
    width: min(320px, 36%);
    padding: 3px 0;
  }
  @container (max-width: 900px) {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    padding: 4px 8px;
    gap: 2px;
    .picker {
      grid-column: 1;
      margin-left: 0;
    }
    .simulation {
      grid-column: 2;
      width: 290px;
    }
    > button {
      justify-self: end;
    }
  }
  @container (max-width: 640px) {
    .picker,
    .simulation {
      grid-column: 1 / -1;
      width: 100%;
    }
  }
`;

const Empty = styled.div`
  display: grid;
  place-content: center;
  gap: 10px;
  color: var(--soft);
`;

const Workspace = styled.div`
  --split: light-dark(#7442b5, #c4a4ff);
  --traced: light-dark(#08795e, #65dabb);
  --warn: light-dark(#9a5000, #ffc06a);
  display: grid;
  grid-template-areas: 'map' 'trace';
  grid-template-columns: minmax(0, 1fr);
  grid-template-rows: minmax(0, 1fr) auto;
  &:has(aside) {
    grid-template-areas: 'map detail' 'trace detail';
    grid-template-columns: minmax(0, 1fr) clamp(300px, 30%, 380px);
  }
  @container (max-width: 800px) {
    &:has(aside) {
      grid-template-areas: 'map' 'trace' 'detail';
      grid-template-columns: minmax(0, 1fr);
      grid-template-rows: minmax(0, 1.3fr) auto minmax(0, 1fr);
    }
  }
`;
