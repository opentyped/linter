import { Alert, MenuItem, TextField } from '@mui/material';

import type { RunSummary } from '@/_components/studio/model';

type RunProps = {
  runs: RunSummary[];
  id?: number;
  select: (id?: number) => void;
  label?: string;
  empty?: string;
};

export function RunSelect({ runs, id, select, label = 'Run', empty = 'Choose a run' }: RunProps) {
  const missing = id !== undefined && !runs.some((row) => row.id === id);
  return (
    <>
      <TextField
        select
        label={label}
        slotProps={{ inputLabel: { shrink: true }, select: { displayEmpty: true } }}
        value={id === undefined ? '' : String(id)}
        onChange={(event) => {
          select(Number(event.target.value) || undefined);
        }}
      >
        <MenuItem value="">{empty}</MenuItem>
        {missing && (
          <MenuItem disabled value={String(id)}>
            #{id} · unavailable
          </MenuItem>
        )}
        {runs.map((row) => (
          <MenuItem key={row.id} value={String(row.id)}>
            #{row.id} · {row.name} · {row.status}
          </MenuItem>
        ))}
      </TextField>
      {missing && (
        <Alert severity="warning">Run #{id} is unavailable. Choose another run or refresh.</Alert>
      )}
    </>
  );
}
