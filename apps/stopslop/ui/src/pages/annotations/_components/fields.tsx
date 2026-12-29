import TextField from '@mui/material/TextField';
import { useId } from 'react';

import { PathInput } from '@/_components/path';
import { Status } from '@/_components/status';
import { listRuns } from '@/api/http';
import { useResource } from '@/store/app';

import { type Annotation, type Draft, lineFields, pathError, scopeOf } from '../model';
import * as S from '../styles';

type Fields = {
  draft: Draft;
  pathIssue?: string;
  update: (patch: Partial<Draft>) => void;
};

type Props = Fields & { groups: Annotation[]; version: number; refresh: () => void };

export function Fields({ draft, update, pathIssue, groups, version, refresh }: Props) {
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
      <Target {...{ draft, update, pathIssue }} />
    </>
  );
}

function Target({ draft, update, pathIssue }: Fields) {
  const directory = draft.scope === 'directory';
  return (
    <S.Fields data-scope={draft.scope}>
      <TextField
        label="Scope"
        name="scope"
        select
        slotProps={{ select: { native: true }, inputLabel: { shrink: true } }}
        value={draft.scope}
        onChange={(e) => {
          const scope = scopeOf(e.target.value);
          update(
            scope === 'lines' && draft.start_line == null
              ? { scope, start_line: 1, end_line: null }
              : { scope },
          );
        }}
      >
        <option value="lines">Lines</option>
        <option value="file">File</option>
        <option value="directory">Directory</option>
      </TextField>
      <PathInput
        name="path"
        kind={directory ? 'directory' : 'file'}
        placeholder={directory ? 'src' : 'src/main.rs'}
        helperText={directory && draft.path !== '.' ? 'Use . for the project root.' : undefined}
        issue={draft.path ? pathIssue : undefined}
        validate={(path) => pathError({ path, scope: draft.scope })}
        symbols={draft.scope === 'lines'}
        required
        value={draft.path}
        onChange={(path) => {
          update({ path });
        }}
        onPick={({ path, line }) => {
          update(line ? { path, start_line: line, end_line: null } : { path });
        }}
      />
      {draft.scope === 'lines' && <Range {...{ draft, update }} />}
    </S.Fields>
  );
}

function Range({ draft, update }: Fields) {
  const start = draft.start_line ?? 0;
  return (
    <>
      <TextField
        label="Start line"
        name={lineFields.start}
        required
        type="number"
        value={start || ''}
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
        placeholder={String(start || '')}
        slotProps={{ htmlInput: { min: start || 1 } }}
        onChange={(e) => {
          update({ end_line: e.target.value ? Number(e.target.value) : null });
        }}
      />
    </>
  );
}
