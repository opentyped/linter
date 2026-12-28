import TextField from '@mui/material/TextField';
import { useId } from 'react';

import { Status } from '@/_components/status';
import { listRuns } from '@/api/http';
import { useResource } from '@/store/app';

import { type Annotation, type Draft, lineFields } from '../model';
import * as S from '../styles';

type Fields = {
  draft: Draft;
  update: (patch: Partial<Draft>) => void;
};

type Props = Fields & { groups: Annotation[]; version: number; refresh: () => void };

export function Fields({ draft, update, groups, version, refresh }: Props) {
  const suggestions = useId();
  const { data, error } = useResource(listRuns, version);
  const run = draft.workflow_id;
  return (
    <>
      <S.Fields>
        <TextField
          label="Group"
          required
          name="group"
          value={draft.group}
          slotProps={{ htmlInput: { list: suggestions } }}
          onChange={(e) => {
            update({ group: e.target.value });
          }}
        />
        <TextField
          label="Workflow run"
          select
          slotProps={{ select: { native: true }, inputLabel: { shrink: true } }}
          value={run ?? ''}
          onChange={(e) => {
            update({ workflow_id: Number(e.target.value) || null });
          }}
        >
          <option value="">None</option>
          {run && !data?.some((item) => item.id === run) && <option value={run}>#{run}</option>}
          {data?.map((item) => (
            <option key={item.id} value={item.id}>
              #{item.id} · {item.name} · {item.status}
            </option>
          ))}
        </TextField>
      </S.Fields>
      <datalist id={suggestions}>
        {[...new Set(groups.map((item) => item.group))].map((name) => (
          <option key={name} value={name} />
        ))}
      </datalist>
      {error && <Status error={error} retry={refresh} />}
      <TextField
        label="Note"
        name="note"
        required
        multiline
        minRows={3}
        maxRows={9}
        value={draft.note}
        onChange={(e) => {
          update({ note: e.target.value });
        }}
      />
      <Range {...{ draft, update }} />
    </>
  );
}

function Range({ draft, update }: Fields) {
  return (
    <S.Fields data-range>
      <TextField
        label="File path"
        name="path"
        placeholder="src/main.rs"
        required
        value={draft.path}
        onChange={(e) => {
          update({ path: e.target.value });
        }}
      />
      <TextField
        label="Start line"
        name={lineFields.start}
        required
        type="number"
        value={draft.start_line || ''}
        slotProps={{ htmlInput: { min: 1 } }}
        onChange={(e) => {
          update({ start_line: Number(e.target.value) });
        }}
      />
      <TextField
        label="End line"
        name={lineFields.end}
        type="number"
        value={draft.end_line ?? ''}
        placeholder={String(draft.start_line)}
        slotProps={{ htmlInput: { min: draft.start_line || 1 } }}
        onChange={(e) => {
          update({ end_line: e.target.value ? Number(e.target.value) : null });
        }}
      />
    </S.Fields>
  );
}
