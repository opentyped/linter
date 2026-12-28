import Button from '@mui/material/Button';
import { useCallback, useEffect, useState } from 'react';

import { progress } from '@/_components/loading';
import Source from '@/_components/source';
import { Status } from '@/_components/status';
import { useResource } from '@/store/app';

import { type Draft, locationOf, rangeError } from '../model';
import { extend, type Preview, preview } from '../source';
import * as S from '../styles';

function useSettledPath(path: string) {
  const [settled, set] = useState(path);
  useEffect(() => {
    if (path === settled) return;
    const timer = window.setTimeout(() => {
      set(path);
    }, 200);
    return () => {
      window.clearTimeout(timer);
    };
  }, [path, settled]);
  return settled === path;
}

export function usePreview(draft: Draft, version: number) {
  const { path, start_line: start, end_line } = draft;
  const end = end_line ?? start;
  const issue = rangeError(draft);
  const ready = useSettledPath(path);
  const load = useCallback(
    (signal: AbortSignal) => preview(path, start, end, signal),
    [path, start, end],
  );
  const initial = useResource(load, version, !issue && ready);
  // An extension belongs only to the exact read that requested it.
  const [more, set] = useState<{ base: Preview; read: typeof load }>();
  const active = !!more && more.base === initial.data;
  const extra = useResource(more?.read ?? load, version, active);
  const { data, error } = active ? extra : initial;

  function expand() {
    if (initial.data && data)
      set({ base: initial.data, read: (signal) => extend(path, data, signal) });
  }

  return { data, error, issue, start, end, location: locationOf(draft), expand };
}

type Props = {
  source: ReturnType<typeof usePreview>;
  refresh: () => void;
  pick?: (line: number, extend: boolean) => void;
};

export function Context({ source, refresh, pick }: Props) {
  const { data, issue, error, start, end, location, expand } = source;
  if (issue) return <small role="status">{issue}</small>;
  if (!data)
    return (
      <>
        <code>{location}</code>
        <Status label={progress.source} error={error} retry={refresh} />
      </>
    );
  const { first, last } = data;
  return (
    <div>
      <S.Bar>
        <strong>Current source</strong>
        <code>{location}</code>
      </S.Bar>
      {pick && <small>Choose a line number. Shift-click another to extend the range.</small>}
      <Source item={first} range={{ start, end: Math.min(end, first.last), pick }} />
      {last && (
        <>
          <Button onClick={expand}>
            Show lines {first.last + 1}–{Math.min(first.last + 61, last.line - 1)}
          </Button>
          <Source item={last} range={{ start: last.line, end, pick }} />
        </>
      )}
    </div>
  );
}
