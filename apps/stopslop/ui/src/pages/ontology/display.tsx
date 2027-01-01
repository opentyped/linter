import styled from '@emotion/styled';
import Diagram from '@mui/icons-material/ViewQuiltOutlined';
import { Checkbox, FormControlLabel, FormHelperText, TextField } from '@mui/material';

import type { OntologyDisplay as Display, OntologyLink as Link } from '@/api/http';

import { Row } from './_components/forms';
import { type Choice, displayOptions } from './display-options';
import type { Editing } from './editing';
import * as S from './styles';

type Options = ReturnType<typeof displayOptions>;

type PickerProps<T> = {
  label: string;
  choice: Choice<T>;
  change: (value?: T) => void;
  empty?: string;
  hint?: string;
  describe?: (value: T) => string;
};

function Picker<T>({
  label,
  choice,
  change,
  empty = 'None',
  hint,
  describe = String,
}: PickerProps<T>) {
  const { options, value, index, missing } = choice;
  if (!options.length && !missing) return null;
  return (
    <TextField
      label={label}
      select
      slotProps={{ select: { native: true }, inputLabel: { shrink: true } }}
      value={value ? index : ''}
      error={missing}
      helperText={missing ? 'Unavailable. Replace or clear this choice.' : hint}
      onChange={(e) => {
        change(e.target.value === '' ? undefined : options[Number(e.target.value)]);
      }}
    >
      <option value="">{empty}</option>
      {missing && value && (
        <option value={-1} disabled>
          {describe(value)}
        </option>
      )}
      {options.map((option, i) => (
        <option key={i} value={i}>
          {describe(option)}
        </option>
      ))}
    </TextField>
  );
}

type ToggleProps = {
  label: string;
  checked?: boolean;
  missing?: boolean;
  change: (checked: boolean) => void;
};

function Toggle({ label, checked, missing, change }: ToggleProps) {
  return (
    <FormControlLabel
      label={label}
      control={
        <Checkbox
          size="small"
          checked={!!checked}
          slotProps={{ input: { 'aria-invalid': missing } }}
          onChange={(e) => {
            change(e.target.checked);
          }}
        />
      }
    />
  );
}

type Settings = {
  display: Display;
  options: Options;
  patch: (changes: Partial<Display>) => void;
};

function RowFields({ display: { rows }, options, patch }: Settings) {
  if (!rows || options.row.missing) return null;
  return (
    <Row>
      <Picker
        label="Row name field"
        choice={options.name}
        empty="Entity name"
        hint={
          options.name.source
            ? 'In order from ' + options.name.source
            : 'Choose a field to use list order.'
        }
        change={(name) => {
          patch({ rows: { ...rows, name, key: name ? rows.key : undefined } });
        }}
      />
      <Picker
        label="Primary key list"
        choice={options.key}
        change={(key) => {
          patch({ rows: { ...rows, key } });
        }}
      />
      <Picker
        label="Row detail"
        choice={options.detail}
        change={(detail) => {
          patch({ rows: { ...rows, detail } });
        }}
      />
      <Picker
        label="Implicit flag"
        choice={options.implicit}
        hint="Exclude flagged rows from the count."
        change={(implicit) => {
          patch({ rows: { ...rows, implicit } });
        }}
      />
    </Row>
  );
}

function CardFields(props: Settings) {
  const { display, options, patch } = props;
  const { card } = display;
  return (
    <>
      <Row>
        <TextField
          required
          label="Diagram button"
          value={display.title}
          error={!display.title.trim()}
          onChange={(e) => {
            patch({ title: e.target.value });
          }}
        />
        <Picker
          label="Card footer"
          choice={options.footer}
          change={(footer) => {
            patch({ footer });
          }}
        />
        <Toggle
          label="Open full graph first"
          checked={display.open_full_graph}
          change={(open_full_graph) => {
            patch({ open_full_graph });
          }}
        />
      </Row>
      <div className="endpoints">
        <Picker
          label="Group cards by parent"
          choice={options.group}
          describe={({ type, verb }) => `${type} → ${verb} → ${card}`}
          hint={display.group_by ? 'Graph containers take precedence.' : undefined}
          change={(group_by) => {
            patch({ group_by });
          }}
        />
        <Picker
          label="Rows on each card"
          choice={options.row}
          hint={display.rows && !display.rows.name ? 'Rows use entity names.' : undefined}
          describe={({ type, verb }) => `${card} → ${verb} → ${type}`}
          change={(rows) => {
            patch({ rows });
          }}
        />
      </div>
      <RowFields {...props} />
    </>
  );
}

function LinkFields({
  link,
  caption,
  change,
}: {
  link: Link;
  caption: Choice<string>;
  change: (link: Link) => void;
}) {
  return (
    <Row>
      <TextField
        required
        label="Legend label"
        value={link.label}
        error={!link.label.trim()}
        onChange={(e) => {
          change({ ...link, label: e.target.value });
        }}
      />
      <TextField
        label="Row badge"
        value={link.badge ?? ''}
        onChange={(e) => {
          change({ ...link, badge: e.target.value });
        }}
      />
      <Picker
        label="Caption field"
        choice={caption}
        change={(value) => {
          change({ ...link, caption: value });
        }}
      />
      <Toggle
        label="Dashed"
        checked={link.dashed}
        change={(dashed) => {
          change({ ...link, dashed });
        }}
      />
    </Row>
  );
}

function Links({ display, options, patch }: Settings) {
  function set(verb: string, value?: Link) {
    const links = new Map(Object.entries(display.links ?? {}));
    if (value) links.set(verb, value);
    else links.delete(verb);
    patch({ links: Object.fromEntries(links) });
  }

  return (
    <section>
      <S.Heading>
        <h2>Links between cards</h2>
      </S.Heading>
      <DiagramFields>
        {!options.links.length && <small>Connect {display.card} to itself to draw links.</small>}
        {options.links.map(({ verb, link, caption, missing }) => (
          <div key={verb} role="group" aria-label={verb}>
            <Toggle
              label={`${display.card} → ${verb} → ${display.card}`}
              checked={!!link}
              missing={missing}
              change={(checked) => {
                set(verb, checked ? { label: verb } : undefined);
              }}
            />
            {missing && <FormHelperText error>Unavailable. Uncheck to remove.</FormHelperText>}
            {link && !missing && (
              <LinkFields
                link={link}
                caption={caption}
                change={(next) => {
                  set(verb, next);
                }}
              />
            )}
          </div>
        ))}
      </DiagramFields>
    </section>
  );
}

export function GraphDisplay({ editing }: { editing: Editing }) {
  const { model, update } = editing;
  const { display } = model;
  const options = displayOptions(model);
  const settings = display && {
    display,
    options,
    patch(changes: Partial<Display>) {
      update({ ...model, display: { ...display, ...changes } });
    },
  };
  return (
    <>
      <S.Intro>
        <S.Title>
          <Diagram />
          <h1>Graph display</h1>
        </S.Title>
        <p>
          {display
            ? `One card per ${display.card}. Only selected links appear in the diagram.`
            : 'Graphs show all entities and relationships. Choose a card type to add a diagram.'}
        </p>
      </S.Intro>
      <S.Panels>
        <section>
          <S.Heading>
            <h2>Card diagram</h2>
          </S.Heading>
          <DiagramFields>
            {!options.card.options.length && <small>Add an entity type to get started.</small>}
            <Picker
              label="Card type"
              choice={options.card}
              empty={display ? 'Remove diagram (full graph only)' : 'Full graph only'}
              change={(card) => {
                update({ ...model, display: card ? { title: card, ...display, card } : undefined });
              }}
            />
            {settings && <CardFields {...settings} />}
          </DiagramFields>
        </section>
        {settings && <Links {...settings} />}
      </S.Panels>
    </>
  );
}

const DiagramFields = styled(S.Rule)`
  .endpoints {
    align-items: flex-start;
  }
  > div:empty {
    display: none;
  }
  [role='group'] > div {
    margin-top: 8px;
  }
`;
