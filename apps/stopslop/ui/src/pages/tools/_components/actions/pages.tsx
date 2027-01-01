import { Button, Checkbox, FormControlLabel, MenuItem, TextField } from '@mui/material';
import { useState } from 'react';

import type { Run } from '@/_components/studio/model';
import type { OutputRequest, Schema } from '@/api/http';
import { allAcceptedStages, toolLabel, workflowTools } from '@/api/tools';

import type { Controls } from './model';
import * as S from './styles';

type Props = Pick<Controls, 'submit' | 'clear'>;

function PageForm({
  submit,
  clear,
  target,
}: Props & { target?: Schema['Changes'] | OutputRequest }) {
  const [offset, seek] = useState('');
  const [limit, resize] = useState('');
  const validOffset = !offset || (Number.isSafeInteger(Number(offset)) && Number(offset) >= 0);
  const validLimit =
    !limit || (Number.isInteger(Number(limit)) && Number(limit) >= 4 && Number(limit) <= 65536);
  return (
    <>
      <S.Fields as="details">
        <summary>Page settings</summary>
        <TextField
          label="Byte offset"
          type="number"
          placeholder="0"
          value={offset}
          error={!validOffset}
          helperText="Use the next offset returned by the previous page."
          onChange={(event) => {
            clear();
            seek(event.target.value);
          }}
        />
        <TextField
          label="Page size in bytes"
          type="number"
          placeholder="16384"
          value={limit}
          error={!validLimit}
          helperText="4 to 65,536 bytes."
          onChange={(event) => {
            clear();
            resize(event.target.value);
          }}
        />
      </S.Fields>
      <Button
        variant="contained"
        disabled={!target || !validLimit || !validOffset}
        onClick={() => {
          if (target)
            submit({
              ...target,
              ...(offset && { offset: Number(offset) }),
              ...(limit && { limit: Number(limit) }),
            });
        }}
      >
        {target && 'run' in target ? 'Inspect changes' : toolLabel(workflowTools.output)}
      </Button>
    </>
  );
}

export function ReadOutput(props: Props) {
  const [id, choose] = useState('');
  const output = Number(id);
  const valid = Number.isSafeInteger(output) && output > 0;
  return (
    <>
      <TextField
        label="Output ID"
        required
        value={id}
        error={!!id && !valid}
        helperText="Use the numeric ID shown in run status or the assignment brief."
        onChange={(e) => {
          props.clear();
          choose(e.target.value);
        }}
      />
      <PageForm key={id} {...props} target={valid ? { output } : undefined} />
    </>
  );
}

export function Changes({ run, ...props }: Props & { run: Run }) {
  const [target, choose] = useState('');
  const [summary, toggle] = useState(false);
  const options = run.stages.flatMap((stage) => [
    ...(stage.snapshot
      ? [{ label: stage.name + ' · Accepted stage', args: { stage: stage.position } }]
      : []),
    ...stage.assignments
      .filter((item) => item.snapshot)
      .map((item) => ({
        label: stage.name + ' · ' + item.name,
        args: { assignment: item.id },
      })),
  ]);
  const selected = options[Number(target) - 1];
  return (
    <>
      <TextField
        label="Compare changes"
        select
        value={target}
        slotProps={{ inputLabel: { shrink: true }, select: { displayEmpty: true } }}
        onChange={(event) => {
          props.clear();
          choose(event.target.value);
        }}
      >
        <MenuItem value="">{allAcceptedStages}</MenuItem>
        {options.map(({ label }, i) => (
          <MenuItem key={i} value={String(i + 1)}>
            {label}
          </MenuItem>
        ))}
      </TextField>
      <FormControlLabel
        label="Show only file names and status"
        control={
          <Checkbox
            checked={summary}
            onChange={(_, checked) => {
              props.clear();
              toggle(checked);
            }}
          />
        }
      />
      <PageForm
        key={target + String(summary)}
        {...props}
        target={{ run: run.id, summary, ...selected?.args }}
      />
    </>
  );
}
