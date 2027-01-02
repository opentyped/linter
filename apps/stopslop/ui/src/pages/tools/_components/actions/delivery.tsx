import { Alert, Button, Checkbox, FormControlLabel, TextField } from '@mui/material';
import { useState } from 'react';

import { trimWhitespace } from '@/_components/markdown/whitespace';
import type { Assignment, Brief, Output, StageState } from '@/_components/studio/model';
import { outputLabel } from '@/_components/studio/task';
import type { Consolidation, Schema } from '@/api/http';
import { toolLabel, workflowTools } from '@/api/tools';

import type { FormProps } from './model';
import * as S from './styles';

type Draft = { value?: string; omit?: boolean; reason?: string };

function reasonIssue(reason: string) {
  return !reason.trim() || new TextEncoder().encode(reason).length > 4096;
}

function annotationIds(value: string) {
  const text = value.trim();
  if (text === '[]') return [];
  const ids = text.split(/[,\s]+/).map(Number);
  if (ids.every((id) => Number.isSafeInteger(id) && id > 0) && new Set(ids).size === ids.length)
    return ids;
}

function readJson(text: string): unknown {
  try {
    return JSON.parse(text.trim()) as unknown;
  } catch {
    return undefined;
  }
}

const inputs = {
  text: {
    hint: 'Write a nonblank Markdown response.',
    parse: (text: string) => (trimWhitespace(text) ? text : undefined),
  },
  annotations: {
    hint: 'Enter distinct annotation IDs separated by commas or spaces, or [] for no annotations.',
    parse: annotationIds,
  },
  data: { hint: 'Enter valid JSON matching the schema.', parse: readJson },
  document: { hint: 'Enter the document ID.', parse: (text: string) => text.trim() || undefined },
  patch: { hint: 'Git captures this patch from the assigned checkout.' },
};

function Deliverable({
  name,
  output,
  draft,
  change,
}: {
  name: string;
  output: Output;
  draft: Draft;
  change: (draft: Draft) => void;
}) {
  const { omit, value, reason } = { value: '', reason: '', ...draft };
  const { hint } = inputs[output.type];
  const multiline = ['text', 'data'].includes(output.type);
  return (
    <S.Fields>
      <strong>
        {name} · {output.template ?? outputLabel(output.type)}
      </strong>
      <p>{output.description}</p>
      {!!output.verify?.length && <small>Checks · {output.verify.join(', ')}</small>}
      {output.type === 'data' && (
        <details>
          <summary>JSON schema</summary>
          <S.Source>{JSON.stringify(output.schema, null, 2)}</S.Source>
        </details>
      )}
      {output.optional && (
        <FormControlLabel
          label={'Omit ' + name}
          control={
            <Checkbox
              checked={!!omit}
              onChange={(_, checked) => {
                change({ ...draft, omit: checked });
              }}
            />
          }
        />
      )}
      {omit ? (
        <TextField
          required
          label={'Reason for omitting ' + name}
          value={reason}
          error={!!reason && reasonIssue(reason)}
          helperText="Explain why in up to 4,096 bytes."
          onChange={(e) => {
            change({ ...draft, reason: e.target.value });
          }}
        />
      ) : output.type === 'patch' ? (
        <p>{hint}</p>
      ) : (
        <TextField
          required
          label={name}
          value={value}
          multiline={multiline}
          minRows={multiline ? 4 : undefined}
          maxRows={output.type === 'text' ? 10 : undefined}
          helperText={hint}
          error={!!value && inputs[output.type].parse(value) === undefined}
          onChange={(e) => {
            change({ ...draft, value: e.target.value });
          }}
        />
      )}
    </S.Fields>
  );
}

function submission(brief: Brief, drafts: Map<string, Draft>, blocked?: string) {
  const { assignment, position } = brief;
  if (blocked !== undefined) {
    if (reasonIssue(blocked)) return;
    return { assignment, position, blocked } satisfies Schema['Submit'];
  }
  const outputs = new Map<string, unknown>();
  const omitted = new Map<string, string>();
  for (const [name, output] of Object.entries(brief.task.outputs)) {
    const { omit, reason = '', value = '' } = drafts.get(name) ?? {};
    if (omit) {
      if (reasonIssue(reason)) return;
      omitted.set(name, reason);
    } else if (output.type !== 'patch') {
      const data = inputs[output.type].parse(value);
      if (data === undefined) return;
      outputs.set(name, data);
    }
  }
  return {
    assignment,
    position,
    outputs: Object.fromEntries(outputs),
    omitted: Object.fromEntries(omitted),
  } satisfies Schema['Submit'];
}

export function Delivery({ brief, submit }: FormProps & { brief: Brief }) {
  const [blocking, pause] = useState(false);
  const [reason, explain] = useState('');
  const [drafts, set] = useState(new Map<string, Draft>());
  const args = submission(brief, drafts, blocking ? reason : undefined);
  return (
    <>
      <p>{brief.task.description}</p>
      <FormControlLabel
        label="Report a blocker"
        control={
          <Checkbox
            checked={blocking}
            onChange={(_, checked) => {
              pause(checked);
            }}
          />
        }
      />
      {blocking ? (
        <TextField
          label="What is blocking this task?"
          multiline
          required
          value={reason}
          helperText="Send only the reason, up to 4,096 bytes. This pauses the assignment and discards draft outputs."
          error={!!reason && reasonIssue(reason)}
          onChange={(event) => {
            explain(event.target.value);
          }}
        />
      ) : (
        Object.entries(brief.task.outputs).map(([name, output]) => (
          <Deliverable
            key={name}
            {...{ name, output }}
            draft={drafts.get(name) ?? {}}
            change={(draft) => {
              set(new Map(drafts).set(name, draft));
            }}
          />
        ))
      )}
      <Button
        variant="contained"
        disabled={!args}
        onClick={() => {
          if (args) submit(args);
        }}
      >
        {blocking ? 'Pause assignment' : 'Submit outputs'}
      </Button>
    </>
  );
}

const fields = {
  decision: 'Decision and rationale',
  action: 'Work completed and verified',
  next: 'Next owner and input or final outcome',
} as const;

export function Consolidate({
  stage,
  item,
  submit,
}: FormProps & { stage: StageState; item: Assignment }) {
  const groups = stage.assignments.filter((group) => group.role === 'group');
  const [reviews, review] = useState(new Map<string, string>());
  const [handoff, edit] = useState({ decision: '', action: '', next: '' });
  const ready =
    groups.every((group) => reviews.get(group.name)?.trim()) &&
    Object.values(handoff).every((text) => text.trim());
  return (
    <>
      {item.selected && <Alert severity="info">Selected alternative · {item.selected}</Alert>}
      {groups.map((group) => (
        <TextField
          key={group.id}
          required
          multiline
          minRows={2}
          label={'Review · ' + group.name}
          helperText={group.objective}
          value={reviews.get(group.name) ?? ''}
          onChange={(e) => {
            review(new Map(reviews).set(group.name, e.target.value));
          }}
        />
      ))}
      <strong>Stage handoff</strong>
      {Object.entries(fields).map(([key, label]) => (
        <TextField
          key={key}
          required
          multiline
          label={label}
          value={handoff[key as keyof typeof fields]}
          onChange={(e) => {
            edit({ ...handoff, [key]: e.target.value });
          }}
        />
      ))}
      <Button
        variant="contained"
        disabled={!ready}
        onClick={() => {
          submit({
            assignment: item.id,
            reviews: Object.fromEntries(reviews),
            handoff,
          } satisfies Consolidation);
        }}
      >
        {toolLabel(workflowTools.consolidate)}
      </Button>
    </>
  );
}
