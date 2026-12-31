import Arrow from '@mui/icons-material/ArrowForwardRounded';
import Delete from '@mui/icons-material/DeleteOutlineRounded';
import Route from '@mui/icons-material/SchemaOutlined';
import { Button, MenuItem, TextField } from '@mui/material';

import { FieldList } from './_components/field-list';
import { type Relation, rolesOf } from './draft';
import type { Editing } from './editing';
import { Sentence } from './entities';
import * as S from './styles';

type Props = { editing: Editing; rule: Relation };

type Edit = {
  rule: Relation;
  patch: (changes: Partial<Relation>) => void;
  names: string[];
  message?: string;
};

function Direction({ rule, names, message, patch }: Edit) {
  const { from, to, verb } = rule;

  function endpoint(side: 'from' | 'to') {
    const missing = message && !rule[side] && (side === 'from' || !!verb.trim());
    return (
      <TextField
        select
        required
        label={side === 'from' ? 'Source type' : 'Target type'}
        value={rule[side]}
        error={!!missing}
        helperText={missing && message}
        onChange={(event) => {
          patch({ [side]: event.target.value });
        }}
      >
        {names.map((name) => (
          <MenuItem key={name} value={name}>
            {name}
          </MenuItem>
        ))}
      </TextField>
    );
  }

  const verbError = message && !!from && (!verb.trim() || !!to);
  return (
    <div className="endpoints">
      {endpoint('from')}
      <Arrow />
      <TextField
        label="Verb"
        required
        autoFocus={!verb}
        value={verb}
        placeholder="reference"
        error={!!verbError}
        helperText={verbError && message}
        onChange={(e) => {
          patch({ verb: e.target.value });
        }}
      />
      <Arrow />
      {endpoint('to')}
    </div>
  );
}

function Wording({ rule, patch, select }: Pick<Edit, 'rule' | 'patch'> & Pick<Editing, 'select'>) {
  const { from, to } = rule;
  return (
    <>
      {' '}
      <TextField
        label="Display label"
        value={rule.label ?? ''}
        placeholder="belongs to"
        helperText="Shown between the two names. Leave empty to use the verb."
        onChange={(e) => {
          patch({ label: e.target.value });
        }}
      />
      <TextField
        label="When to use this relationship"
        multiline
        minRows={2}
        maxRows={6}
        value={rule.description ?? ''}
        placeholder="When should this relationship be used?"
        onChange={(e) => {
          patch({ description: e.target.value });
        }}
      />
      {(from || to) && (
        <div className="end-links">
          <small>Go to type</small>
          {[...new Set([from, to].filter(Boolean))].map((type) => (
            <Button
              key={type}
              onClick={() => {
                select({ type });
              }}
            >
              {type}
            </Button>
          ))}
        </div>
      )}
    </>
  );
}

export function Relationship({ editing, rule }: Props) {
  const { model, update, select, issue } = editing;
  const { from, to, verb, id } = rule;
  const names = Object.keys(model.types);
  const related = issue?.at === id ? issue : undefined;
  const message = related?.field === undefined ? related?.error : undefined;
  const index = model.relations.indexOf(rule);

  function patch(changes: Partial<Relation>) {
    update({ ...model, relations: model.relations.with(index, { ...rule, ...changes }) });
  }

  function remove() {
    update({ ...model, relations: model.relations.toSpliced(index, 1) });
    select(from ? { type: from } : 'guide');
  }

  return (
    <>
      <S.Intro>
        <S.Title>
          <Route />
          <h1>{verb.trim() && from && to ? <Sentence rule={rule} /> : 'New relationship'}</h1>
          <Button color="error" startIcon={<Delete />} onClick={remove}>
            Remove relationship
          </Button>
        </S.Title>
        <p>Define how two entities connect. Each field below describes the link between them.</p>
      </S.Intro>
      <S.Panels>
        <section>
          <S.Heading>
            <h2>Direction and wording</h2>
          </S.Heading>
          <S.Rule>
            <Direction {...{ rule, patch, names, message }} />
            <Wording {...{ rule, patch, select }} />{' '}
          </S.Rule>
        </section>
        <FieldList
          group={rolesOf(model, rule)}
          issue={related}
          change={(roles) => {
            patch({ roles });
          }}
        />
      </S.Panels>
    </>
  );
}
