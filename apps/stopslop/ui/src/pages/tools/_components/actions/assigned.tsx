import { Alert, Button, MenuItem, TextField } from '@mui/material';
import { useState } from 'react';

import type { Tool } from '@/api/http';
import { assignmentParam } from '@/api/routes';
import { toolLabel } from '@/api/tools';
import { draftGuard } from '@/route';

import { isWorkflow, type Submit } from './model';
import * as S from './styles';

type Field = {
  type?: string | string[];
  items?: Field;
  description?: string;
  enum?: string[];
  anyOf?: Field[];
};

function kind(field: Field) {
  const type = Array.isArray(field.type) ? field.type.find((t) => t !== 'null') : field.type;
  if (type === 'array' && field.items?.type === 'object') return 'records';
  return type;
}

function choices(field: Field) {
  if (kind(field) === 'boolean') return ['true', 'false'];
  return field.enum ?? field.anyOf?.find((item) => item.enum)?.enum;
}

function parse(name: string, field: Field, value: string) {
  switch (kind(field)) {
    case 'integer': {
      const number = Number(value);
      if (!Number.isSafeInteger(number)) throw new Error('Enter an integer for ' + name);
      return number;
    }
    case 'array':
      return value
        .split('\n')
        .map((line) => line.trim())
        .filter(Boolean);
    case 'boolean':
      return value === 'true';
    case 'records':
    case 'object':
      return JSON.parse(value) as unknown;
    default:
      return name === 'item' ? (JSON.parse(value) as unknown) : value;
  }
}

function Input({ name, field, required }: { name: string; field: Field; required: boolean }) {
  const options = choices(field);
  const type = kind(field);
  const number = type === 'integer';
  const lines = type === 'array';
  const json = name === 'item' || type === 'records' || type === 'object';
  const multiline = lines || json || ['body', 'note', 'starter', 'request'].includes(name);
  const suffix = lines
    ? ' · One per line'
    : type === 'records'
      ? ' · JSON array'
      : json
        ? ' · JSON'
        : '';
  return (
    <TextField
      name={name}
      required={required}
      select={!!options}
      defaultValue=""
      label={name.replaceAll('_', ' ') + suffix}
      type={number ? 'number' : 'text'}
      multiline={multiline}
      minRows={multiline ? 3 : undefined}
      helperText={field.description}
    >
      {options && <MenuItem value="">Default</MenuItem>}
      {options?.map((value) => (
        <MenuItem key={value} value={value}>
          {value}
        </MenuItem>
      ))}
    </TextField>
  );
}

type Props = { tool: Tool; submit: Submit; busy: boolean; assignment?: string };

// The library editors use fixed-project endpoints. In another checkout take fields
// directly from discovery, so even revision reads and updates stay in that checkout.
export function AssignedFields({ tool, submit, busy, assignment }: Props) {
  const [version, reset] = useState(0);
  const [dirty, edit] = useState(false);
  const [error, fail] = useState('');
  const schema = tool.inputSchema;
  const workflow = isWorkflow(tool.name);
  const fields = Object.entries(schema.properties ?? {}).filter(
    ([name]) => (name !== assignmentParam || workflow) && (name !== 'directory' || !assignment),
  );
  const writes =
    /_(?:save|link|manage|note|create|append|delete|claim|submit|consolidate|start)$/.test(
      tool.name,
    );

  function run(form: HTMLFormElement) {
    const data = new FormData(form);
    const args: Record<string, unknown> = {};
    try {
      for (const [name, field] of fields) {
        const value = data.get(name);
        if (typeof value === 'string' && value) args[name] = parse(name, field as Field, value);
      }
    } catch (reason) {
      fail(String(reason));
      return;
    }
    if (writes && !window.confirm(toolLabel(tool.name) + ' in the selected checkout?')) return;
    submit(args, () => {
      edit(false);
      if (writes) reset(version + 1);
    });
  }

  return (
    <S.Form
      key={version}
      onChange={() => {
        edit(writes);
        fail('');
      }}
      onSubmit={(event) => {
        event.preventDefault();
        run(event.currentTarget);
      }}
    >
      <draftGuard.UnsavedChanges dirty={dirty} saving={busy && writes} />
      {fields.map(([name, field]) => (
        <Input
          key={name}
          name={name}
          field={field as Field}
          required={name === 'directory' || !!schema.required?.includes(name)}
        />
      ))}
      {error && <Alert severity="warning">{error}</Alert>}
      <Button variant="contained" type="submit">
        {toolLabel(tool.name)}
      </Button>
    </S.Form>
  );
}
