import Add from '@mui/icons-material/Add';
import Edit from '@mui/icons-material/EditOutlined';
import { Button, Checkbox, FormControlLabel, MenuItem, TextField } from '@mui/material';
import { useState } from 'react';

import {
  type Field,
  fieldErrors,
  type FieldGroup,
  fieldValue,
  type Issue,
  type Property,
  sourcesFor,
} from '../draft';
import * as S from '../styles';
import { Form, Row } from './forms';

const kinds = { text: 'Text', integer: 'Integer', boolean: 'Boolean', list: 'Text list' };

type Props = {
  group: FieldGroup;
  change: (fields: Field[]) => void;
  issue?: Issue;
};

type FieldProps = {
  group: FieldGroup;
  row: Field;
  edit: (row: Field) => void;
  remove: () => void;
  done: () => void;
  invalid: boolean;
};

function rules(value: Property) {
  const { choices, values_from, same_length_as } = value;
  return [
    choices?.length ? choices.join(' · ') : undefined,
    values_from && 'Values from ' + values_from,
    same_length_as && 'Length matches ' + same_length_as,
  ]
    .filter(Boolean)
    .join(' · ');
}

type Controls = Pick<FieldProps, 'row' | 'group' | 'edit'> & {
  change: (patch: Partial<Property>) => void;
  errors: ReturnType<typeof fieldErrors>;
};

function Restrictions({ row, group, edit, change, errors }: Controls) {
  const { value } = row;
  const { kind } = value;
  const options = sourcesFor(group, row);

  if (kind === 'list' && !options.length && !value.values_from && !value.same_length_as)
    return null;

  function restriction(key: 'values_from' | 'same_length_as') {
    const selected = value[key];
    if (!options.length && !selected) return null;
    return (
      <TextField
        select
        label={key === 'values_from' ? 'Values from' : 'Same length as'}
        value={selected ?? ''}
        error={!!errors[key]}
        helperText={errors[key]}
        onChange={(event) => {
          change({ [key]: event.target.value || undefined });
        }}
      >
        <MenuItem value="">No restriction</MenuItem>
        {errors[key] && (
          <MenuItem value={selected ?? ''} disabled>
            {selected}
          </MenuItem>
        )}
        {options.map((source) => (
          <MenuItem key={source} value={source}>
            {source}
          </MenuItem>
        ))}
      </TextField>
    );
  }

  return (
    <Row>
      {kind === 'text' && (
        <TextField
          label="Choices, one per line"
          multiline
          maxRows={5}
          placeholder="Any text"
          value={row.choicesText ?? value.choices?.join('\n') ?? ''}
          error={!!errors.choices}
          helperText={errors.choices}
          onChange={(e) => {
            edit({ ...row, choicesText: e.target.value });
          }}
        />
      )}
      {restriction('values_from')}
      {kind === 'list' && restriction('same_length_as')}
    </Row>
  );
}

function FieldType({ row, group, edit, change, errors }: Controls) {
  const { value, name } = row;
  const { kind } = value;
  const property = group.noun === 'property';
  return (
    <Row>
      <TextField
        required
        autoFocus
        label={property ? 'Property name' : 'Field name'}
        value={name}
        error={!!errors.name}
        helperText={errors.name}
        onChange={(e) => {
          edit({ ...row, name: e.target.value });
        }}
      />
      <TextField
        select
        label="Value type"
        value={kind}
        onChange={(e) => {
          change({ kind: e.target.value as Property['kind'] });
        }}
      >
        {Object.entries(kinds).map(([key, label]) => (
          <MenuItem key={key} value={key}>
            {label}
          </MenuItem>
        ))}
      </TextField>
      <FormControlLabel
        control={
          <Checkbox
            size="small"
            checked={!!value.required}
            onChange={(e) => {
              change({ required: e.target.checked });
            }}
          />
        }
        label="Required"
      />
    </Row>
  );
}

function FieldForm({ group, row, edit, remove, done, invalid }: FieldProps) {
  const { value } = row;
  const { kind } = value;
  const errors = fieldErrors(row, group);
  const messages = !row.name && !invalid ? { ...errors, name: undefined } : errors;
  const property = group.noun === 'property';
  const { noun } = group;

  function change(patch: Partial<Property>) {
    edit({ ...row, value: { ...value, ...patch } });
  }

  return (
    <Form
      className="inline"
      onSubmit={(event) => {
        event.preventDefault();
        done();
      }}
    >
      <FieldType {...{ row, group, edit, change }} errors={messages} />
      <TextField
        multiline
        maxRows={5}
        label="Description"
        value={value.description ?? ''}
        placeholder={
          property
            ? 'What does this property record?'
            : 'What does this field describe about the relationship?'
        }
        onChange={(e) => {
          change({ description: e.target.value || undefined });
        }}
      />
      {(kind === 'text' || kind === 'list') && (
        <Restrictions {...{ row, group, edit, change, errors }} />
      )}{' '}
      <div className="actions">
        <Button color="error" onClick={remove}>
          Remove {noun}
        </Button>
        <Button type="submit" variant="outlined" disabled={Object.values(errors).some(Boolean)}>
          Done
        </Button>
      </div>
    </Form>
  );
}

function FieldPreview({
  row,
  group,
  open,
}: Pick<FieldProps, 'row' | 'group'> & { open: () => void }) {
  const { noun } = group;
  const value = fieldValue(row);
  const error = Object.values(fieldErrors(row, group)).find(Boolean);
  const constraints = rules(value);
  return (
    <button
      type="button"
      className="field"
      aria-label={`Edit ${noun} ${row.name || 'without a name'}`}
      onClick={open}
    >
      <code>{row.name || 'Unnamed ' + noun}</code>
      <span className="kind">{kinds[value.kind]}</span>
      <span className="requirement" data-required={!!value.required}>
        {value.required ? 'Required' : 'Optional'}
      </span>
      <span className="explain">
        {value.description}
        {constraints && <small>{constraints}</small>}
        {error && <strong role="alert">{error}</strong>}
      </span>
      <Edit />
    </button>
  );
}

export function FieldList({ group, change, issue }: Props) {
  const { fields, noun } = group;
  const [opened, setOpened] = useState<{ id?: number; issue?: Issue }>();
  const selected = issue?.field !== undefined && issue !== opened?.issue ? issue.field : opened?.id;

  function expand(id?: number) {
    setOpened({ id, issue });
  }

  function add() {
    const id = (fields.at(-1)?.id ?? -1) + 1;
    change([...fields, { id, name: '', value: { kind: 'text' } }]);
    expand(id);
  }

  return (
    <section>
      <S.Heading>
        <h2>
          {noun === 'property' ? 'Properties' : 'Relationship fields'}{' '}
          <small>{fields.length}</small>
        </h2>
        <Button size="small" startIcon={<Add />} onClick={add}>
          Add {noun}
        </Button>
      </S.Heading>
      <S.Rows>
        {!fields.length && (
          <p>
            {noun === 'property'
              ? 'Add a property to describe each entity of this type.'
              : 'This relationship has no additional fields.'}
          </p>
        )}
        {fields.map((row, i) => {
          if (selected === row.id)
            return (
              <FieldForm
                key={row.id}
                invalid={issue?.field === row.id}
                {...{ row, group }}
                edit={(next) => {
                  expand(row.id);
                  change(fields.with(i, next));
                }}
                remove={() => {
                  expand(undefined);
                  change(fields.toSpliced(i, 1));
                }}
                done={() => {
                  expand(undefined);
                }}
              />
            );
          return (
            <FieldPreview
              key={row.id}
              {...{ row, group }}
              open={() => {
                expand(row.id);
              }}
            />
          );
        })}
      </S.Rows>
    </section>
  );
}
