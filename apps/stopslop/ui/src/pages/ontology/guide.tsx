import Add from '@mui/icons-material/Add';
import Graph from '@mui/icons-material/HubOutlined';
import Book from '@mui/icons-material/MenuBookOutlined';
import { Button, TextField } from '@mui/material';
import { Link } from 'react-router';

import { ontologyName } from '@/_components/design/ontology';
import type { KnowledgeView } from '@/api/http';
import { flowPath, graphPath } from '@/api/routes';

import type { Editing } from './editing';
import type { Actions } from './navigation';
import * as S from './styles';

type Props = Actions & { editing: Editing; view: KnowledgeView; name: string };

function Uses({ view, name }: Pick<Props, 'view' | 'name'>) {
  const graphs = view.graphs.filter((g) => g.ontology === name);
  const flows = view.flows.filter((f) => graphs.some((g) => f.graphs.includes(g.name)));
  if (!graphs.length) return null;
  return (
    <section>
      <S.Heading>
        <h2>
          Graphs using this ontology <small>{graphs.length}</small>
        </h2>
      </S.Heading>
      <S.Rows>
        {graphs.map((g) => (
          <Link key={g.name} to={graphPath({ graph_name: g.name })}>
            <Graph fontSize="small" />
            <span>
              <strong>{g.name}</strong>
              <small>{g.purpose}</small>
            </span>
          </Link>
        ))}
      </S.Rows>
      {!!flows.length && (
        <>
          <S.Heading>
            <h2>
              Flows using these graphs <small>{flows.length}</small>
            </h2>
          </S.Heading>
          <S.Rows>
            {flows.map((f) => (
              <Link key={f.name} to={flowPath(f.name)}>
                <span>
                  <strong>{f.name}</strong>
                  <small>{f.description}</small>
                </span>
              </Link>
            ))}
          </S.Rows>
        </>
      )}
    </section>
  );
}

function Guidance({ name, editing }: Pick<Props, 'name' | 'editing'>) {
  const { model, update, issue, title, rename } = editing;
  return (
    <>
      {' '}
      {!name && (
        <TextField
          autoFocus
          required
          label="Ontology name"
          value={title}
          placeholder="Database"
          error={issue?.at === 'name'}
          helperText={issue?.at === 'name' && issue.error}
          onChange={(e) => {
            rename(e.target.value);
          }}
        />
      )}
      <TextField
        required
        label="Purpose"
        multiline
        minRows={2}
        maxRows={6}
        value={model.description}
        error={issue?.at === 'purpose'}
        helperText={issue?.at === 'purpose' && issue.error}
        placeholder="What questions should a graph answer?"
        onChange={(e) => {
          update({ ...model, description: e.target.value });
        }}
      />
      <TextField
        required
        label="How to build a graph"
        multiline
        minRows={4}
        maxRows={14}
        value={model.construction}
        error={issue?.at === 'usage'}
        helperText={issue?.at === 'usage' && issue.error}
        placeholder="Where should someone start? Which relationships should they follow and verify?"
        onChange={(e) => {
          update({ ...model, construction: e.target.value });
        }}
      />
    </>
  );
}

export function Guide({ editing, view, name, addType, addRelation }: Props) {
  const hasTypes = !!Object.keys(editing.model.types).length;
  return (
    <>
      <S.Intro>
        <S.Title>
          <Book />
          <h1>{name ? ontologyName(name) : 'New ontology'}</h1>
        </S.Title>
        <p>An ontology defines the types and relationships that a knowledge graph can use.</p>
      </S.Intro>
      <S.Panels>
        <section>
          <S.Heading>
            <h2>Purpose &amp; guide</h2>
          </S.Heading>
          <S.Rule>
            <Guidance name={name} editing={editing} />{' '}
            <div className="end-links">
              <Button startIcon={<Add />} variant="outlined" onClick={addType}>
                Add entity type
              </Button>
              <Button
                startIcon={<Add />}
                variant="outlined"
                disabled={!hasTypes}
                onClick={addRelation}
              >
                Connect types
              </Button>
            </div>
          </S.Rule>
        </section>
        <Uses name={name} view={view} />{' '}
      </S.Panels>
    </>
  );
}
