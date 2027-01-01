import Browse from '@mui/icons-material/FormatListBulleted';
import Graph from '@mui/icons-material/HubOutlined';
import { Alert, Button, IconButton } from '@mui/material';
import { useEffect, useRef, useState } from 'react';

import { GraphDialog } from '@/_components/design/graph-editor';
import { OntologyTabs } from '@/_components/design/tabs';
import { resourceOrigins } from '@/api/tools';
import { draftGuard } from '@/route';

import { GraphDisplay } from './display';
import { type Editing, type EditorProps, type Selection, useOntologyEdit } from './editing';
import { EntityDetail, TypeDialog } from './entities';
import { Relationship } from './fields';
import { Guide } from './guide';
import { type Actions, Navigator } from './navigation';
import * as S from './styles';

type DetailProps = Pick<EditorProps, 'view' | 'name'> & Actions & { editing: Editing };

function Detail(props: DetailProps) {
  const { editing, view, addRelation } = props;
  const { selected, model } = editing;
  if (selected === 'display') return <GraphDisplay editing={editing} />;
  if (selected !== 'guide') {
    if ('type' in selected) {
      const spec = model.types[selected.type];
      if (spec)
        return (
          <EntityDetail
            key={selected.type}
            {...{ editing, view, addRelation, spec }}
            name={selected.type}
          />
        );
    } else {
      const rule = model.relations.find((r) => r.id === selected.relation);
      if (rule) return <Relationship key={rule.id} {...{ editing, rule }} />;
    }
  }
  return <Guide {...props} />;
}

function Panel(props: DetailProps) {
  const { selected, issue } = props.editing;
  const content = useRef<HTMLElement>(null);
  useEffect(() => {
    if (content.current) content.current.scrollTop = 0;
  }, [selected]);

  useEffect(() => {
    if (!issue) return;
    const invalid = content.current?.querySelector<HTMLElement>('[aria-invalid="true"]');
    if (invalid) {
      invalid.focus();
      invalid.scrollIntoView({ block: 'center' });
    }
  }, [issue]);

  return (
    <article ref={content}>
      <Detail {...props} />
    </article>
  );
}

function Saving({
  editing,
  action,
  graphs,
  name,
}: {
  editing: Editing;
  action: string;
  graphs: string[];
  name: string;
}) {
  const { busy, blocked, dirty, save, discard } = editing;
  return (
    <>
      {graphs.length > 0 && (
        <small className="scope" title={graphs.join(', ')}>
          Checks {graphs.length} {graphs.length === 1 ? 'graph' : 'graphs'} on save
        </small>
      )}
      <Button disabled={busy} onClick={discard}>
        {name ? 'Discard' : 'Cancel'}
      </Button>
      <Button
        variant="contained"
        aria-label={action}
        disabled={blocked || !dirty}
        onClick={() => {
          void save();
        }}
      >
        <span className="full">{action}</span>
        <span className="short">{name ? 'Save' : 'Create'}</span>
      </Button>
    </>
  );
}

function Toolbar({
  editing,
  name,
  view,
  start,
}: Pick<EditorProps, 'name' | 'view'> & { editing: Editing; start: () => void }) {
  const builtIn = view.presets.includes(name);
  const local = builtIn && view.ontology_revisions[name] !== 'new';
  const uses = view.graphs.filter((g) => g.ontology === name);
  if (!name || editing.dirty) {
    const action = !name
      ? 'Create ontology'
      : builtIn && !local
        ? 'Save project override'
        : 'Save ontology';
    return <Saving {...{ editing, name, action }} graphs={uses.map((g) => g.name)} />;
  }
  return (
    <>
      {builtIn && (
        <small className="origin">
          {local ? resourceOrigins.override : resourceOrigins.builtin}
        </small>
      )}
      {!!uses.length && (
        <Button
          onClick={() => {
            editing.select('guide');
          }}
          title={uses.map((g) => g.name).join(', ')}
        >
          {uses.length} {uses.length === 1 ? 'graph' : 'graphs'}
        </Button>
      )}
      <Button variant="contained" startIcon={<Graph />} onClick={start}>
        New graph
      </Button>
    </>
  );
}

export function Editor(props: EditorProps & { keys: string[]; create: () => void }) {
  const { name, view, reload, keys, create } = props;
  const state = useOntologyEdit(props);
  const { model, selected, update, error, busy, issue } = state;
  const [dialog, open] = useState<'graph' | 'type'>();
  const [browsing, browse] = useState(false);

  function select(selection: Selection) {
    state.select(selection);
    browse(false);
  }

  function addRelation() {
    const id = (model.relations.at(-1)?.id ?? -1) + 1;
    const from = typeof selected === 'object' && 'type' in selected ? selected.type : '';
    const rule = { id, from, verb: '', to: '', roles: [] };
    update({ ...model, relations: [...model.relations, rule] });
    select({ relation: id });
  }

  const editing = {
    ...state,
    select,
    save: () => {
      browse(false);
      return state.save();
    },
  };
  const actions = {
    editing,
    addRelation,
    addType: () => {
      open('type');
    },
  };
  const close = () => {
    open(undefined);
  };
  return (
    <>
      <draftGuard.UnsavedChanges dirty={state.dirty} saving={busy} />
      <S.Navigation>
        <IconButton
          title="Browse types and relationships"
          className="browse"
          size="small"
          aria-expanded={browsing}
          onClick={() => {
            browse(!browsing);
          }}
        >
          <Browse fontSize="small" />
        </IconButton>
        <OntologyTabs
          {...{ view, name, keys, busy, reload }}
          create={() => {
            if (draftGuard.canLeave(state.dirty)) create();
          }}
        />
        <Toolbar
          {...{ name, view, editing }}
          start={() => {
            open('graph');
          }}
        />
      </S.Navigation>
      {(error ?? issue) && <Alert severity="error">{error ?? issue?.error}</Alert>}
      <S.Body inert={busy} data-browse={browsing}>
        <Navigator {...actions} />
        <Panel {...actions} {...{ name, view }} />
      </S.Body>
      {dialog === 'type' && <TypeDialog {...{ editing, close }} />}
      {dialog === 'graph' && <GraphDialog initial={name} {...{ view, reload, close }} />}
    </>
  );
}
