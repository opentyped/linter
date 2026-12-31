import styled from '@emotion/styled';
import Code from '@mui/icons-material/Code';
import { Button, Dialog, DialogActions, DialogContent, DialogTitle } from '@mui/material';
import { useCallback, useState } from 'react';

import { progress } from '@/_components/loading';
import { Status } from '@/_components/status';
import { sourceWindow } from '@/api/code';
import { type CodeReference as Reference, createSelection } from '@/api/http';
import { layerLink } from '@/api/routes';
import { useResource } from '@/store/app';

import Source from './index';

function locationOf({ anchor, status }: Reference) {
  const start = status.line;
  if (!start) return { title: anchor.path, target: anchor.path };
  const path = `${anchor.path}:${start}`;
  if (!anchor.line || !anchor.end_line) return { title: path, target: path, context: 10 };
  const end = start + (anchor.end_line - anchor.line);
  const center = Math.min(start + 30, Math.floor((start + end) / 2));
  return {
    title: end > start ? `${path}–${end}` : path,
    target: `${anchor.path}:${center}`,
    context: Math.min(30, end - center + 2),
    range: { start, end },
  };
}

function Preview({ link, close }: { link: Reference; close: () => void }) {
  const { title, target, context, range } = locationOf(link);
  const { anchor } = link;
  const [version, retry] = useState(0);
  const read = useCallback(
    async (signal: AbortSignal) => {
      const query = { targets: [target], context };
      const result = await createSelection({ code_expand: query }, signal);
      const item = result.files
        .flatMap((file) => file.items)
        .find((row) => row.source !== undefined);
      if (!item) throw new Error(result.notice ?? 'No source at this location.');
      return item;
    },
    [target, context],
  );
  const { data, error } = useResource(read, version);
  const excerpt = data && sourceWindow(data);
  const last = excerpt && excerpt.line + excerpt.count - 1;
  const clipped = range && last && range.end > last ? { start: range.start, end: last } : undefined;
  return (
    <Dialog open fullWidth maxWidth="md" aria-label="Linked source" onClose={close}>
      <DialogTitle sx={{ overflowWrap: 'anywhere' }}>{anchor.declaration ?? title}</DialogTitle>
      <DialogContent dividers>
        {anchor.declaration && <p>{title}</p>}
        {data ? (
          <>
            {clipped && <p>Preview ends at line {clipped.end}.</p>}
            <Source item={data} range={clipped ?? range} />
          </>
        ) : (
          <Status
            error={error}
            label={progress.source}
            retry={() => {
              retry(version + 1);
            }}
          />
        )}
      </DialogContent>
      <DialogActions>
        <Button href={layerLink(anchor.path)}>Open in Layers</Button>
        <Button onClick={close}>Close</Button>
      </DialogActions>
    </Dialog>
  );
}

export function SourceReference({ link }: { link: Reference }) {
  const { anchor, status } = link;
  const [open, show] = useState(false);
  const available = status.state === 'current' || status.state === 'changed';
  const { title: location } = locationOf(link);
  return (
    <Location>
      <button
        type="button"
        disabled={!available}
        onClick={() => {
          show(true);
        }}
      >
        <Code />
        {anchor.declaration ?? location}
      </button>
      {anchor.declaration && <small>{location}</small>}
      <small data-warn={status.state !== 'current'}>Source {status.state}</small>
      {open && (
        <Preview
          link={link}
          close={() => {
            show(false);
          }}
        />
      )}
    </Location>
  );
}

const Location = styled.div`
  display: grid;
  gap: 3px;
  margin-block: 4px;
  overflow-wrap: anywhere;
  small {
    color: var(--soft);
    font-size: 12px;
  }
  svg {
    vertical-align: middle;
    font-size: 15px;
    margin-right: 4px;
  }
  button {
    background: none;
    padding: 0;
    border: none;
    color: var(--accent);
    font: 12px var(--mono);
    overflow-wrap: anywhere;
    text-align: start;
    &:enabled {
      cursor: pointer;
    }
    &:enabled:hover {
      text-decoration: underline;
    }
    &:disabled {
      color: var(--soft);
    }
  }
  small[data-warn='true'] {
    color: light-dark(#975100, #ffc579);
  }
`;
