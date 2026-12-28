import Button from '@mui/material/Button';
import MenuItem from '@mui/material/MenuItem';
import TextField from '@mui/material/TextField';
import { useState } from 'react';

import { Markdown } from '@/_components/markdown';
import { validId, workflowsLink } from '@/_components/studio/model';
import { draftGuard } from '@/route';

import type { FormProps } from './model';
import * as S from './styles';

const scopes = {
  arch_overview: ['Path', 'Leave blank for the project architecture.', 'View architecture'],
  arch_rules: [
    'Rule names',
    'One name per line or separated by commas. Leave blank for all rules.',
    'Show rules',
  ],
  arch_dependencies: [
    'Path',
    'Optional file or directory. Shows dependencies in both directions and order violations.',
    'Show dependencies',
  ],
  arch_check: [
    'Project paths',
    'One path per line. Leave blank to check the whole project.',
    'Check project',
  ],
};

export function isInspection(name: string): name is keyof typeof scopes {
  return Object.hasOwn(scopes, name);
}

export function Inspect({ name, submit }: FormProps & { name: keyof typeof scopes }) {
  const [value, set] = useState('');
  const [label, helperText, action] = scopes[name];
  const singlePath = name === 'arch_overview' || name === 'arch_dependencies';

  function run() {
    const entries = value
      .split(name === 'arch_rules' ? /[,\n]/ : /\n/)
      .map((s) => s.trim())
      .filter(Boolean);
    if (!entries.length) submit({});
    else if (singlePath) submit({ path: value.trim() });
    else if (name === 'arch_rules') submit({ names: entries });
    else submit({ paths: entries });
  }

  return (
    <>
      <TextField
        {...{ label, helperText, value }}
        multiline={!singlePath}
        minRows={singlePath ? undefined : 3}
        onChange={(e) => {
          set(e.target.value);
        }}
      />
      <Button variant="contained" onClick={run}>
        {action}
      </Button>
    </>
  );
}

function Editors() {
  return (
    <S.Links>
      <Button href="#/skills">Edit skills and tasks</Button>
      <Button href={workflowsLink}>Edit workflows</Button>
    </S.Links>
  );
}

export function Lookup({ submit }: FormProps) {
  const [kind, choose] = useState('');
  const [id, set] = useState('');
  return (
    <>
      <TextField
        label={kind ? 'Definition type' : 'All definitions'}
        value={kind}
        select
        onChange={(e) => {
          choose(e.target.value);
          set('');
        }}
      >
        <MenuItem value="">All definitions</MenuItem>
        <MenuItem value="skill">Skills</MenuItem>
        <MenuItem value="task">Tasks</MenuItem>
        <MenuItem value="workflow">Workflows</MenuItem>
      </TextField>
      {kind && (
        <TextField
          label={kind === 'workflow' ? 'Workflow ID' : 'ID (group/name)'}
          helperText="Leave blank to list all entries of this type."
          value={id}
          onChange={(e) => {
            set(e.target.value);
          }}
        />
      )}
      <Button
        variant="contained"
        onClick={() => {
          submit(kind ? { kind, id: id.trim() || undefined } : {});
        }}
      >
        {id.trim() ? 'Read definition' : 'List definitions'}
      </Button>
      <Editors />
    </>
  );
}

function parse(text: string) {
  try {
    const item: unknown = JSON.parse(text);
    if (item && typeof item === 'object' && 'id' in item && typeof item.id === 'string')
      return item;
  } catch {
    return undefined;
  }
}

export function Definition({ submit, saving }: FormProps & { saving: boolean }) {
  const [raw, toggle] = useState(false);
  const [text, set] = useState('');
  const [id, identify] = useState('');
  const [body, write] = useState('');
  const [saved, remember] = useState({ id: '', body: '', text: '' });
  const dirty = id !== saved.id || body !== saved.body || text !== saved.text;
  const item = raw ? parse(text) : { id, body };
  const valid = raw ? !!item : validId(id, 'skill') && !!body.trim();

  function save() {
    if (saving || !valid || !item) return;
    const message =
      'Save ' + String(item.id) + '? This replaces any existing definition for future runs.';
    if (!confirm(message)) return;
    const next = raw ? { ...saved, text } : { ...saved, id, body };
    submit({ item }, () => {
      remember(next);
    });
  }

  return (
    <>
      <draftGuard.UnsavedChanges dirty={dirty} saving={saving} />
      <Editors />
      <TextField
        label="Editor"
        select
        value={raw ? 'raw' : 'skill'}
        onChange={(e) => {
          toggle(e.target.value === 'raw');
        }}
      >
        <MenuItem value="skill">Skill</MenuItem>
        <MenuItem value="raw">Complete definition · JSON</MenuItem>
      </TextField>
      {raw ? (
        <TextField
          label="Skill, task or workflow object"
          slotProps={{
            input: { sx: { fontFamily: 'var(--editor)', fontSize: 'var(--editor-size)' } },
          }}
          multiline
          minRows={7}
          value={text}
          error={!!text && !item}
          helperText="Paste one object with an id, without the item wrapper."
          onChange={(e) => {
            set(e.target.value);
          }}
        />
      ) : (
        <>
          <TextField
            label="ID (group/name)"
            value={id}
            helperText="Use lowercase letters, digits, - or _ in each part."
            onChange={(e) => {
              identify(e.target.value);
            }}
          />
          <Markdown label="Instructions (Markdown)" value={body} onChange={write} />
        </>
      )}
      <Button disabled={saving || !valid} variant="contained" onClick={save}>
        Save definition
      </Button>
    </>
  );
}
