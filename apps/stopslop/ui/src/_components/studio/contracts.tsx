import styled from '@emotion/styled';
import {
  Autocomplete,
  Button,
  Checkbox,
  FormControlLabel,
  MenuItem,
  TextField,
} from '@mui/material';

import { nameLimit, type Output, part, type Task } from './model';
import * as S from './styles';
import { checkoutChecks, outputLabel } from './task';

const checks = [
  'scope',
  'documents',
  'knowledge',
  ...checkoutChecks,
  'review',
  'knowledge_review',
  'approval',
] satisfies NonNullable<Output['verify']>;
const kinds = {
  text: 'One nonblank Markdown response.',
  data: 'JSON checked against an inline schema.',
  document: 'A current project document matching a template.',
  patch: 'Changes collected from the assigned Git checkout.',
  annotations: 'A collection of source annotation IDs.',
};

const defaultSchema = '{\n  "type": "object"\n}';

type Row = Omit<Output, 'schema' | 'template'> & {
  name: string;
  schema?: string;
  template: string;
};

export function outputRows(outputs: Task['outputs']): Row[] {
  return Object.entries(outputs).map(([name, { schema, template, ...output }]) => ({
    ...output,
    name,
    template: template ?? '',
    schema: schema == null ? undefined : JSON.stringify(schema, null, 2),
  }));
}

function parseSchema(text = defaultSchema) {
  try {
    const value: unknown = JSON.parse(text);
    if (value && typeof value === 'object' && !Array.isArray(value) && Object.keys(value).length)
      return value;
  } catch {
    // Keep incomplete JSON in the draft while editing.
  }
}

function validName(value: string) {
  return part.test(value) && value.length <= nameLimit;
}

export function outputIssue(rows: Row[]) {
  if (!rows.length) return 'Add an output.';
  if (new Set(rows.map((row) => row.name)).size !== rows.length) return 'Use unique output names.';
  for (const [index, row] of rows.entries()) {
    if (!validName(row.name))
      return 'Name output ' + String(index + 1) + ' using lowercase letters, digits, - or _.';
    if (!row.description.trim()) return 'Describe output ' + row.name + '.';
    if (row.type === 'document' && !validName(row.template))
      return 'Enter a template ID for ' + row.name + '.';
    if (row.type === 'data' && !parseSchema(row.schema))
      return 'Enter a nonempty JSON Schema object for ' + row.name + '.';
  }
  return '';
}

export function contracts(rows: Row[]): Task['outputs'] {
  return Object.fromEntries(
    rows.map(({ name, schema, template, ...output }) => {
      if (output.type === 'data') return [name, { ...output, schema: parseSchema(schema) }];
      if (output.type === 'document') return [name, { ...output, template }];
      return [name, output];
    }),
  );
}

export function Contracts({ rows, change }: { rows: Row[]; change: (rows: Row[]) => void }) {
  return (
    <section aria-label="Task outputs">
      <S.SheetBar>
        <b>Outputs</b>
        <Button
          onClick={() => {
            change([...rows, { name: '', type: 'text', description: '', template: '' }]);
          }}
        >
          + Add output
        </Button>
      </S.SheetBar>
      {rows.map((row, index) => (
        <OutputFields
          key={index}
          row={row}
          update={(patch) => {
            change(rows.with(index, { ...row, ...patch }));
          }}
          remove={() => {
            change(rows.toSpliced(index, 1));
          }}
        />
      ))}
    </section>
  );
}

type Props = { row: Row; update: (patch: Partial<Row>) => void; remove: () => void };

function OutputFields({ row, update, remove }: Props) {
  return (
    <Block>
      <S.Actions>
        <TextField
          required
          label="Output name"
          value={row.name}
          onChange={(e) => {
            update({ name: e.target.value });
          }}
        />
        <TextField
          select
          label="Type"
          value={row.type}
          sx={{ minWidth: 140 }}
          onChange={(e) => {
            update({ type: e.target.value as Output['type'] });
          }}
        >
          {Object.keys(kinds).map((type) => (
            <MenuItem key={type} value={type}>
              {outputLabel(type)}
            </MenuItem>
          ))}
        </TextField>
        <FormControlLabel
          label="Optional"
          control={
            <Checkbox
              size="small"
              checked={!!row.optional}
              onChange={(_, optional) => {
                update({ optional });
              }}
            />
          }
        />
        <Button color="error" onClick={remove}>
          Remove output
        </Button>
      </S.Actions>
      <small>{kinds[row.type]}</small>
      <TextField
        label="Output description"
        required
        multiline
        value={row.description}
        onChange={(e) => {
          update({ description: e.target.value });
        }}
      />
      <OutputFormat row={row} update={update} />
      <Autocomplete
        multiple
        filterSelectedOptions
        options={checks}
        value={row.verify ?? []}
        onChange={(_, verify) => {
          update({ verify });
        }}
        renderInput={(params) => <TextField {...params} label="Additional checks" />}
      />
    </Block>
  );
}

const Block = styled.div`
  display: grid;
  grid-template-columns: minmax(0, 1fr);
  gap: 12px;
  padding: 16px;
  margin-top: 12px;
  border: 1px solid var(--line);
  border-radius: 8px;
  small {
    color: var(--soft);
  }
  summary {
    cursor: pointer;
    font-weight: 600;
  }
  details[open] > summary {
    margin-bottom: 12px;
  }
`;

function OutputFormat({ row, update }: Pick<Props, 'row' | 'update'>) {
  const invalid = row.type === 'data' && !parseSchema(row.schema);
  return (
    <>
      {row.type === 'document' && (
        <TextField
          required
          label="Template ID"
          value={row.template}
          onChange={(e) => {
            update({ template: e.target.value });
          }}
        />
      )}
      {row.type === 'data' && (
        <details>
          <summary>Validation schema{invalid && ' · Invalid'}</summary>
          <TextField
            label="Inline JSON Schema"
            required
            fullWidth
            multiline
            minRows={3}
            maxRows={14}
            slotProps={{
              htmlInput: { spellCheck: false, style: { fontFamily: 'monospace', fontSize: 13 } },
            }}
            value={row.schema ?? defaultSchema}
            error={invalid}
            helperText={
              invalid ? 'Enter a nonempty JSON object.' : 'Keep references inside this schema.'
            }
            onChange={(e) => {
              update({ schema: e.target.value });
            }}
          />
        </details>
      )}
    </>
  );
}
