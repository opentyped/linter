import Workflow from '@mui/icons-material/AccountTreeOutlined';
import Add from '@mui/icons-material/Add';
import Edit from '@mui/icons-material/EditOutlined';
import Claims from '@mui/icons-material/FormatListBulleted';
import Hub from '@mui/icons-material/HubOutlined';
import Pending from '@mui/icons-material/PendingActionsOutlined';
import Questions from '@mui/icons-material/QuestionAnswerOutlined';
import Refresh from '@mui/icons-material/Refresh';
import Architecture from '@mui/icons-material/SchemaOutlined';
import { Alert, Button, IconButton, LinearProgress } from '@mui/material';
import { useState } from 'react';
import { Link, useNavigate } from 'react-router';

import { GraphDialog } from '@/_components/design/graph-editor';
import type { DesignPage } from '@/_components/design/knowledge';
import { OntologyLink } from '@/_components/design/ontology';
import { GraphTabs } from '@/_components/design/tabs';
import { Status } from '@/_components/status';
import { graphPath, ontologyPath } from '@/api/routes';

import { ArchitectureMap } from './architecture/map';
import { ContainerMenu, useContainerEditor } from './containers/menu';
import { Details } from './details';
import { Diagram } from './diagram';
import { Editor } from './edit';
import { GraphControls } from './manage';
import { type DialogChoice, graphFile, refreshGraph, review, type View } from './model';
import { EntityMap } from './network';
import { SchemaMap } from './schema/map';
import { GraphLinks } from './scope';
import * as S from './styles';

type Props = {
  view: View;
  reload: () => void;
  open: (dialog: DialogChoice) => void;
  editContainer?: (name: string) => void;
};

function Actions({ view, open, reload, editContainer }: Props) {
  const questions = view.graph.questions?.length ?? 0;
  const { total } = review(view);
  return (
    <nav aria-label="Graph actions">
      {editContainer && <ContainerMenu view={view} edit={editContainer} />}
      <GraphControls {...{ view, reload }} />
      {!view.version && !!view.projection.edges.length && (
        <Button
          component={Link}
          to="/workflows/knowledge"
          title="Knowledge workflow"
          aria-label="Knowledge workflow"
          startIcon={<Workflow />}
        >
          <span>Knowledge workflow</span>
        </Button>
      )}
      {!!questions && (
        <Button
          title="Open questions"
          aria-label="Open questions"
          startIcon={<Questions />}
          onClick={() => {
            open('questions');
          }}
        >
          <span>Questions</span>
        </Button>
      )}
      {!!total && (
        <Button
          title="Review"
          aria-label="Review"
          startIcon={<Pending />}
          color="warning"
          onClick={() => {
            open('review');
          }}
        >
          <span>Review</span>
        </Button>
      )}
    </nav>
  );
}

function Start({ view, create }: { view: View; create: () => void }) {
  const available = !!Object.keys(view.ontologies).length;
  return (
    <S.Start>
      <Hub />
      {view.graphs.length ? (
        <h2>Choose a graph above to explore its entities and relationships.</h2>
      ) : available ? (
        <>
          <h2>Create your first graph</h2>
          <p>
            Give it a name and a purpose. Choose one ontology to define its entity types and
            relationships.
          </p>
          <Button variant="contained" startIcon={<Add />} onClick={create}>
            New graph
          </Button>
        </>
      ) : (
        <>
          <h2>Create an ontology first</h2>
          <p>An ontology defines the types of entities and relationships your graph can use.</p>
          <Button component={Link} to={ontologyPath()} variant="contained">
            Open ontologies
          </Button>
        </>
      )}
    </S.Start>
  );
}

function EmptyGraph({ view }: { view: View }) {
  return (
    <S.Start>
      <Hub />
      {view.version ? (
        <>
          <h2>This revision is empty</h2>
          <Link to={graphPath({ graph_name: view.graph_name })}>Return to {view.graph_name}</Link>
        </>
      ) : (
        <>
          <h2>This graph is empty</h2>
          <p>
            Ask your agent to connect entities in “{view.graph_name}” using the{' '}
            <Link to="/workflows/knowledge">knowledge workflow</Link>.
          </p>
        </>
      )}
      <code>{graphFile(view.graph_name, view.version)}</code>
    </S.Start>
  );
}

function hasSchema(view: View) {
  return (
    view.graph.ontology === 'database' &&
    Object.values(view.graph.entities).some((entity) => entity.type === 'Database') &&
    Object.values(view.graph.entities).some((entity) => entity.type === 'Table')
  );
}

function Graph({
  view,
  detail,
  depth,
  refresh,
  editContainer,
}: Pick<DesignPage, 'view' | 'detail' | 'depth' | 'refresh'> & Pick<Props, 'editContainer'>) {
  const schema = hasSchema(view);
  const code = view.graph.ontology === 'code';
  const [mode, show] = useState(schema ? 'schema' : code ? 'trace' : 'entities');
  if (!Object.keys(view.graph.entities).length) return <EmptyGraph view={view} />;
  const projected = !!view.projection.edges.length;
  const choices = [
    { mode: 'trace', label: 'Domains', icon: Architecture, available: code },
    { mode: 'schema', label: 'Schema', icon: Workflow, available: schema },
    { mode: 'entities', label: 'Entity map', icon: Hub, available: true },
    { mode: 'claims', label: 'Claims', icon: Claims, available: projected },
  ];
  const controls = (
    <>
      {choices
        .filter((c) => c.available && mode !== c.mode)
        .map(({ mode: next, icon: Icon, label }) => (
          <Button
            key={next}
            size="small"
            color="inherit"
            onClick={() => {
              show(next);
            }}
          >
            <Icon />
            {label}
          </Button>
        ))}
      <GraphLinks view={view} />
    </>
  );
  if (code && mode === 'trace') return <ArchitectureMap {...{ view, controls }} focus={detail} />;
  if (schema && mode === 'schema')
    return <SchemaMap {...{ view, controls, editContainer }} focus={detail} />;
  return projected && mode === 'claims' ? (
    <Diagram {...{ view, depth, refresh, controls }} focus={detail} />
  ) : (
    <EntityMap {...{ view, controls, editContainer }} focus={detail} />
  );
}

function Header({
  view,
  open,
  reload,
  create,
  edit,
  editContainer,
}: Props & { create: () => void; edit: () => void }) {
  return (
    <S.Header>
      <div>
        {view.graphs.length ? <GraphTabs {...{ view, create }} /> : <h2>Knowledge graphs</h2>}
        <IconButton title={refreshGraph} aria-label={refreshGraph} size="small" onClick={reload}>
          <Refresh fontSize="small" />
        </IconButton>
      </div>
      {view.graph_name && (
        <div className="metadata">
          <div className="purpose">
            <h2>{view.graph.purpose}</h2>
            {!view.version && (
              <IconButton
                title="Edit purpose"
                aria-label="Edit purpose"
                size="small"
                onClick={edit}
              >
                <Edit fontSize="small" />
              </IconButton>
            )}
          </div>
          <OntologyLink name={view.graph.ontology} />
          <Actions {...{ view, open, reload, editContainer }} />
        </div>
      )}
    </S.Header>
  );
}

export function KnowledgeGraph({
  view,
  detail,
  error,
  refresh,
  pending,
  depth,
  reload,
}: DesignPage) {
  const [dialog, open] = useState<DialogChoice>();
  const { editContainer, containerEditor } = useContainerEditor(view, reload);
  const [mode, setMode] = useState<'new' | 'purpose'>();
  const navigate = useNavigate();
  const selected =
    Object.hasOwn(view.graph.assertions, detail) || Object.hasOwn(view.concepts, detail);
  const row = view.projection.edges.find((edge) => edge.members.includes(detail));

  function saved(id?: string) {
    open(undefined);
    reload();
    if (id !== undefined) void navigate(graphPath(view, id));
  }

  function create() {
    setMode('new');
  }

  return (
    <S.Page aria-busy={pending}>
      <div>
        <Header
          {...{ view, open, reload, create, editContainer }}
          edit={() => {
            setMode('purpose');
          }}
        />
        {pending && <LinearProgress aria-label="Updating graph" />}
        {error && <Status error={error} retry={reload} />}
        {view.graph_name && detail && !selected && !pending && (
          <Alert severity="warning">
            This selection is no longer in the graph.{' '}
            <Link to={graphPath(view)}>Clear selection</Link>
          </Alert>
        )}
      </div>
      {view.graph_name ? (
        <S.Workspace>
          <Graph key={view.graph_name} {...{ view, detail, depth, refresh, editContainer }} />
          {selected && (
            <S.Panel key={detail} aria-label="Graph details">
              <Details {...{ view, open, row, reload }} id={detail} />
            </S.Panel>
          )}
        </S.Workspace>
      ) : (
        <Start {...{ view, create }} />
      )}
      {mode && (
        <GraphDialog
          {...{ view, reload }}
          editPurpose={mode === 'purpose'}
          close={() => {
            setMode(undefined);
          }}
        />
      )}
      {containerEditor}
      {dialog && (
        <Editor
          {...{ dialog, view, saved, reload }}
          close={() => {
            open(undefined);
          }}
        />
      )}
    </S.Page>
  );
}
