import Add from '@mui/icons-material/Add';
import TypeIcon from '@mui/icons-material/CategoryOutlined';
import Next from '@mui/icons-material/ChevronRightRounded';
import Edit from '@mui/icons-material/EditOutlined';
import {
  Button,
  Dialog,
  DialogActions,
  DialogContent,
  DialogTitle,
  FormHelperText,
  TextField,
} from '@mui/material';
import { useState } from 'react';

import { normalized } from '@/_components/design/ontology';
import type { KnowledgeView } from '@/api/http';

import { FieldList } from './_components/field-list';
import { Form } from './_components/forms';
import { type Draft, type Entity, propertiesOf, type Relation } from './draft';
import type { Editing } from './editing';
import * as S from './styles';

type TypeProps = {
  editing: Editing;
  original?: string;
  close: () => void;
};

function withType(
  model: Draft,
  original: string | undefined,
  next: { name: string; value: Entity },
) {
  const { name, value } = next;
  if (!original) return { ...model, types: { ...model.types, [name]: value } };
  const types = Object.entries(model.types).map(([key, spec]) =>
    key === original ? [name, value] : [key, spec],
  );
  const relations = model.relations.map((r) => ({
    ...r,
    from: r.from === original ? name : r.from,
    to: r.to === original ? name : r.to,
  }));
  const { display } = model;
  const nextModel = { ...model, types: Object.fromEntries(types) as Draft['types'], relations };
  if (display && name !== original) {
    const { card, group_by, rows } = display;
    nextModel.display = {
      ...display,
      card: card === original ? name : card,
      group_by: group_by?.type === original ? { ...group_by, type: name } : group_by,
      rows: rows?.type === original ? { ...rows, type: name } : rows,
    };
  }
  return nextModel;
}

function useType({ editing, original, close }: TypeProps) {
  const { model, update, select } = editing;
  const entity = original ? model.types[original] : undefined;
  const [title, setTitle] = useState(original ?? '');
  const [description, describe] = useState(entity?.description ?? '');
  const [sense, identify] = useState(entity?.sense ?? '');
  const name = title.trim();
  const linked = original && model.relations.some((r) => r.to === original || r.from === original);
  const duplicate = Object.keys(model.types).some(
    (k) => k !== original && normalized(k) === normalized(name),
  );
  const ready = name && description.trim() && !duplicate;

  function apply() {
    if (!ready) return;
    const value = {
      description: description.trim(),
      sense: sense.trim() || undefined,
      properties: entity?.properties ?? [],
    };
    update(withType(model, original, { name, value }));
    select({ type: name });
    close();
  }

  function remove() {
    if (!original || linked) return;
    const types = Object.fromEntries(
      Object.entries(model.types).filter(([key]) => key !== original),
    );
    update({ ...model, types });
    select('guide');
    close();
  }

  return {
    apply,
    remove,
    ready,
    linked,
    duplicate,
    title,
    setTitle,
    description,
    describe,
    sense,
    identify,
    name,
  };
}

export function TypeDialog(props: TypeProps) {
  const { original, close } = props;
  const form = useType(props);
  const { title, description, sense, name, ready, linked, duplicate } = form;
  return (
    <Dialog open fullWidth maxWidth="xs" onClose={close} aria-labelledby="type-title">
      <DialogTitle id="type-title">{original ? 'Edit entity type' : 'New entity type'}</DialogTitle>
      <DialogContent>
        <Form
          onSubmit={(event) => {
            event.preventDefault();
            form.apply();
          }}
          id="type-form"
        >
          <TextField
            autoFocus
            required
            label="Type name"
            value={title}
            placeholder="Table"
            error={duplicate}
            helperText={duplicate ? 'This type already exists.' : undefined}
            onChange={(e) => {
              form.setTitle(e.target.value);
            }}
          />
          <TextField
            required
            multiline
            minRows={2}
            maxRows={6}
            label="Type description"
            value={description}
            placeholder="What does one instance of this type represent?"
            onChange={(e) => {
              form.describe(e.target.value);
            }}
          />
          <TextField
            label="WordNet sense (optional)"
            value={sense}
            placeholder="08283156-n"
            onChange={(e) => {
              form.identify(e.target.value);
            }}
          />
          {linked && (
            <FormHelperText>
              {original !== name
                ? 'Renaming updates the endpoints of every connected relationship.'
                : 'Remove or redirect its relationships before removing this type.'}
            </FormHelperText>
          )}
        </Form>
      </DialogContent>
      <DialogActions>
        {original && (
          <Button sx={{ mr: 'auto' }} disabled={!!linked} color="error" onClick={form.remove}>
            Remove type
          </Button>
        )}
        <Button onClick={close}>Cancel</Button>
        <Button type="submit" form="type-form" variant="contained" disabled={!ready}>
          {original ? 'Done' : 'Add type'}
        </Button>
      </DialogActions>
    </Dialog>
  );
}

export function Sentence({ rule }: { rule: Relation }) {
  return (
    <span className="sentence">
      <span>{rule.from || 'Source'}</span>
      <b>{(rule.label ?? rule.verb) || '→'}</b>
      <span>{rule.to || 'Target'}</span>
    </span>
  );
}

type EntityProps = {
  editing: Editing;
  view: KnowledgeView;
  name: string;
  spec: Entity;
  addRelation: () => void;
};

function Connections({
  name,
  editing,
  addRelation,
}: Pick<EntityProps, 'name' | 'editing' | 'addRelation'>) {
  const { model, select } = editing;
  const relations = model.relations.filter((r) => r.from === name || r.to === name);
  return (
    <section>
      <S.Heading>
        <h2>
          Type relationships <small>{relations.length}</small>
        </h2>
        <Button startIcon={<Add />} onClick={addRelation}>
          Add relationship
        </Button>
      </S.Heading>
      <S.Rows>
        {!relations.length && <p>Connect {name} to an entity type to define a relationship.</p>}
        {relations.map((rule) => (
          <button
            type="button"
            key={rule.id}
            className="relation"
            onClick={() => {
              select({ relation: rule.id });
            }}
          >
            <Sentence rule={rule} />
            <span className="explain">{rule.description}</span>
            {!!rule.roles.length && (
              <span className="count">
                {rule.roles.length} {rule.roles.length === 1 ? 'field' : 'fields'}
              </span>
            )}
            <Next fontSize="small" />
          </button>
        ))}
      </S.Rows>
    </section>
  );
}

export function EntityDetail({ editing, view, name, spec, addRelation }: EntityProps) {
  const [open, edit] = useState(false);
  const { model, update, issue } = editing;
  const term = spec.sense && view.type_meanings[spec.sense];
  return (
    <>
      <S.Intro>
        <S.Title>
          <TypeIcon />
          <h1>{name}</h1>
          <Button
            startIcon={<Edit />}
            onClick={() => {
              edit(true);
            }}
          >
            Edit type
          </Button>
        </S.Title>
        <p>{spec.description}</p>
        {term ? (
          <details>
            <summary>WordNet · {spec.sense}</summary>
            <p>{term.gloss}</p>
            {term.paths.map((path, i) => (
              <small key={i}>{path.map((t) => t.label).join(' → ')}</small>
            ))}
          </details>
        ) : (
          spec.sense && <small>WordNet · {spec.sense}</small>
        )}
      </S.Intro>
      <S.Panels>
        <FieldList
          group={propertiesOf(spec)}
          issue={issue?.chosen === name && issue.at === undefined ? issue : undefined}
          change={(properties) => {
            update({ ...model, types: { ...model.types, [name]: { ...spec, properties } } });
          }}
        />
        <Connections {...{ name, editing, addRelation }} />{' '}
      </S.Panels>
      {open && (
        <TypeDialog
          editing={editing}
          original={name}
          close={() => {
            edit(false);
          }}
        />
      )}
    </>
  );
}
