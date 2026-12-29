import TextField from '@mui/material/TextField';
import { useState } from 'react';

import { linkedRun } from '@/_components/library';
import { progress } from '@/_components/loading';
import { Status } from '@/_components/status';
import { listRuns } from '@/api/http';
import { useResource } from '@/store/app';

type Props = {
  run?: number | null;
  setRun: (id?: number) => void;
};

function RunSelect({
  run,
  setRun,
  options,
  empty,
}: Props & { options: Map<number, string>; empty?: string }) {
  return (
    <TextField
      select
      size="small"
      label={linkedRun}
      slotProps={{ select: { native: true }, inputLabel: { shrink: true } }}
      value={run ?? ''}
      onChange={(event) => {
        setRun(Number(event.target.value) || undefined);
      }}
    >
      {empty && <option value="">{empty}</option>}
      {run && !options.has(run) && <option value={run}>#{run}</option>}
      {[...options].map(([id, label]) => (
        <option key={id} value={id}>
          {label}
        </option>
      ))}
    </TextField>
  );
}

export function RunPicker({ linked, ...props }: Props & { linked: boolean }) {
  const [attempt, retry] = useState(0);
  const { data, error } = useResource(listRuns, attempt);
  if (!data)
    return (
      <Status
        label={progress.runs}
        error={error}
        retry={() => {
          retry((n) => n + 1);
        }}
      />
    );
  if (!data.length && !props.run) return null;
  const options = new Map(data.map(({ id, name, status }) => [id, `#${id} · ${name} · ${status}`]));
  return <RunSelect {...props} options={options} empty={linked ? undefined : 'None'} />;
}
