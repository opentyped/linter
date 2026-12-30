import styled from '@emotion/styled';
import { Alert, Button, Dialog, DialogActions, DialogContent, DialogTitle } from '@mui/material';
import { useCallback } from 'react';

import { getCatalogComparison } from '@/api/http';
import { useResource } from '@/store/app';

import { Loading } from '../loading';
import type { Document, Kind } from './model';

type Props = { kind: Kind; id: string; draft?: Document };

export function Comparison({ close, ...props }: Props & { close: () => void }) {
  return (
    <Dialog open fullWidth maxWidth="lg" onClose={close}>
      <DialogTitle>Compare {props.id}</DialogTitle>
      <DialogContent dividers>
        <Definitions {...props} />
      </DialogContent>
      <DialogActions>
        <Button onClick={close}>Close</Button>
      </DialogActions>
    </Dialog>
  );
}

function Definitions({ kind, id, draft }: Props) {
  const load = useCallback(() => getCatalogComparison(kind, id), [kind, id]);
  const { data, error } = useResource(load, 0);
  if (error) return <Alert severity="error">{error}</Alert>;
  if (!data) return <Loading label="Loading definitions…" />;
  if (!data.builtin) return 'This project definition has no built-in version.';
  return (
    <Changes
      builtin={data.builtin}
      current={draft ?? data.current}
      label={draft ? 'Unsaved draft' : 'Saved definition'}
    />
  );
}

function printable(value: unknown) {
  if (value === undefined) return 'Absent';
  return typeof value === 'string' ? value : JSON.stringify(value, null, 2);
}

type Difference = { path: string; before: unknown; after: unknown };

// Show the changed fields in long workflows without repeating unrelated stages.
function differences(before: unknown, after: unknown, path = ''): Difference[] {
  if (before === after) return [];
  if (
    !before ||
    !after ||
    typeof before !== 'object' ||
    typeof after !== 'object' ||
    Array.isArray(before) !== Array.isArray(after)
  )
    return [{ path, before, after }];
  const left = new Map<string, unknown>(Object.entries(before));
  const right = new Map<string, unknown>(Object.entries(after));
  return [...new Set([...left.keys(), ...right.keys()])].flatMap((key) => {
    const segment = Array.isArray(before) ? String(Number(key) + 1) : key;
    return differences(left.get(key), right.get(key), path ? path + ' › ' + segment : segment);
  });
}

function Changes({
  builtin,
  current,
  label,
}: {
  builtin: Document;
  current: Document;
  label: string;
}) {
  const changes = differences(builtin, current);
  if (!changes.length) return <>This definition matches the built-in version.</>;
  return (
    <>
      {changes.map(({ path, before, after }) => (
        <section key={path}>
          <h3>{path}</h3>
          <Pair>
            <div>
              <strong>Built-in</strong>
              <pre>{printable(before)}</pre>
            </div>
            <div>
              <strong>{label}</strong>
              <pre>{printable(after)}</pre>
            </div>
          </Pair>
        </section>
      ))}
    </>
  );
}

const Pair = styled.div`
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(min(100%, 320px), 1fr));
  gap: 14px;
  strong {
    color: var(--soft);
    font-size: 12px;
  }
  pre {
    padding: 12px;
    background: var(--plane);
    border-radius: 6px;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    font-size: 13px;
    line-height: 1.55;
  }
`;
