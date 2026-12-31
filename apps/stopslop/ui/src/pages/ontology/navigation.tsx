import Add from '@mui/icons-material/Add';
import Book from '@mui/icons-material/MenuBookOutlined';
import { IconButton } from '@mui/material';

import type { Editing } from './editing';
import { Sentence } from './entities';
import * as S from './styles';

export type Actions = { addType: () => void; addRelation: () => void };

export function Navigator({ editing, addType, addRelation }: Actions & { editing: Editing }) {
  const { model, selected, select } = editing;
  const types = Object.entries(model.types);
  return (
    <S.Rail aria-label="Ontology structure">
      <button
        type="button"
        className="guide"
        aria-current={selected === 'guide' ? 'page' : undefined}
        onClick={() => {
          select('guide');
        }}
      >
        <Book fontSize="small" /> Purpose &amp; guide
      </button>
      <div>
        <h2>
          Entity types <small>{types.length}</small>
        </h2>
        <IconButton title="Add entity type" size="small" onClick={addType}>
          <Add fontSize="small" />
        </IconButton>
      </div>
      {!types.length && <p>Add a type to start.</p>}
      {types.map(([type, spec]) => (
        <button
          key={type}
          type="button"
          className="type"
          aria-current={
            selected !== 'guide' && 'type' in selected && selected.type === type
              ? 'page'
              : undefined
          }
          onClick={() => {
            select({ type });
          }}
        >
          <span>{type}</span>
          <small title="Properties">{spec.properties.length}</small>
        </button>
      ))}
      <div>
        <h2>
          Relationships <small>{model.relations.length}</small>
        </h2>
        <IconButton
          title="Add relationship"
          size="small"
          disabled={!types.length}
          onClick={addRelation}
        >
          <Add fontSize="small" />
        </IconButton>
      </div>
      {!model.relations.length && <p>Connect two types or link a type to itself.</p>}
      {model.relations.map((rule) => (
        <button
          key={rule.id}
          type="button"
          className="relationship"
          aria-current={
            selected !== 'guide' && 'relation' in selected && selected.relation === rule.id
              ? 'page'
              : undefined
          }
          onClick={() => {
            select({ relation: rule.id });
          }}
        >
          <Sentence rule={rule} />
        </button>
      ))}
    </S.Rail>
  );
}
