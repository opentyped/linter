import styled from '@emotion/styled';
import Refresh from '@mui/icons-material/Refresh';
import { Alert, Button, IconButton } from '@mui/material';
import { type ReactNode, useCallback, useContext, useMemo, useState } from 'react';
import { Link, useLocation } from 'react-router';

import { Status } from '@/_components/status';
import { type FlowLibrary, getFlows, type Schema } from '@/api/http';
import { documentLink, flowPath } from '@/api/routes';
import { ProjectVersion, useResource } from '@/store/app';

import { type FlowView, ordered } from './layout';
import { FlowMap } from './map';
import { Browse, FlowIndex, FlowPicker, type FlowSelection } from './navigation';
import { Simulation } from './simulation';
import { Inspector } from './step';
import { Timeline } from './trace';

type RefreshProps = { reload: () => void; error?: string };

export function Flows({ detail }: { detail: string }) {
  return <Library key={detail} name={detail} />;
}

function Library({ name }: { name: string }) {
  const project = useContext(ProjectVersion);
  const read = useCallback((signal: AbortSignal) => getFlows(signal, name || undefined), [name]);
  const [request, refresh] = useState<{ attempt: number; previous?: FlowLibrary }>({ attempt: 0 });
  const { data, error } = useResource(read, project + request.attempt);
  const library = data ?? request.previous;

  function reload() {
    // Keep the diagram and any open note editor mounted during a refresh.
    refresh({ attempt: request.attempt + 1, previous: library });
  }

  if (!library)
    return (
      <>
        <Status error={error} label="Loading flows…" retry={reload} />
        {error && name && <Browse />}
      </>
    );
  const { current, flows } = library;
  return (
    <Page aria-busy={!data && !error}>
      {name && current?.name === name ? (
        <Explorer view={current} {...{ flows, reload, error }} />
      ) : (
        <>
          <Header {...{ reload, error }}>
            <strong>Flows</strong>
          </Header>
          <FlowIndex {...{ name, flows }} />
        </>
      )}
    </Page>
  );
}

function Header({ reload, error, children }: RefreshProps & { children: ReactNode }) {
  return (
    <div>
      <Bar>
        <IconButton title="Refresh flows" size="small" onClick={reload}>
          <Refresh fontSize="small" />
        </IconButton>
        {children}
      </Bar>
      {error && <Status error={error} retry={reload} />}
    </div>
  );
}

function RunControls({
  view,
  show,
}: {
  view: FlowView;
  show: (trace?: Schema['FlowTrace']) => void;
}) {
  if (view.source_stale) {
    return (
      <Alert severity="warning">
        The <a href={documentLink(view.source.document)}>procedure source</a> changed or is missing.
        Review the steps before simulating.
      </Alert>
    );
  }
  return (
    <Simulation
      key={view.revision}
      name={view.name}
      revision={view.revision}
      scenarios={view.definition.scenarios}
      show={show}
    />
  );
}

function visitIndex(step: string | null, state: unknown, trace?: Schema['FlowTrace']) {
  if (typeof state === 'number' && trace?.frames[state]?.step === step) return state;
  return trace?.frames.findIndex((frame) => frame.step === step) ?? -1;
}

function Explorer({ view, flows, reload, error }: FlowSelection & RefreshProps) {
  const { name, definition: flow } = view;
  const location = useLocation();
  const state: unknown = location.state;
  const [run, setRun] = useState<{ revision: string; trace?: Schema['FlowTrace'] }>();
  const trace = !view.source_stale && run?.revision === view.revision ? run.trace : undefined;
  const nodes = useMemo(() => ordered(flow), [flow]);
  const step = new URLSearchParams(location.search).get('step');
  const selected = nodes.find((node) => node.id === step);
  const visit = visitIndex(step, state, trace);

  function show(trace?: Schema['FlowTrace']) {
    setRun({ revision: view.revision, trace });
  }

  return (
    <>
      <Header {...{ reload, error }}>
        <FlowPicker {...{ view, flows }} />
        <div className="simulation">
          <RunControls {...{ view, show }} />
          {step && !selected && (
            <Alert
              severity="warning"
              action={
                <Button component={Link} to={flowPath(name)}>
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
        <FlowMap {...{ nodes, view, selected, trace, visit }} />
        {trace && (
          <Timeline
            {...{ name, trace, visit }}
            clear={() => {
              show();
            }}
          />
        )}
        {selected && <Inspector key={selected.id} {...{ view, selected, trace, visit, reload }} />}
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
  display: grid;
  grid-template-columns: auto minmax(0, 1fr) auto;
  align-items: center;
  background: var(--surface);
  border-bottom: 1px solid var(--line);
  padding: 5px 12px;
  gap: 5px;
  .simulation {
    width: min(46cqi, 415px);
    padding: 3px 0;
    overflow-wrap: anywhere;
    a:not(.MuiButton-root) {
      color: inherit;
    }
  }
  @container (max-width: 720px) {
    grid-template-columns: auto minmax(0, 1fr);
    padding: 4px 8px;
    gap: 2px;
    .simulation {
      grid-column: 1 / -1;
      width: 100%;
    }
  }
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
