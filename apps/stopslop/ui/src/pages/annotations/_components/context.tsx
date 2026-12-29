import Button from '@mui/material/Button';
import { useCallback, useEffect, useState } from 'react';

import { progress } from '@/_components/loading';
import Source from '@/_components/source';
import { Status } from '@/_components/status';
import { useResource } from '@/store/app';

import {
  type Annotation,
  type Draft,
  linesOf,
  locationOf,
  pathError,
  rangeError,
  scopeOf,
} from '../model';
import { extend, type Preview, preview, sourceRevision, verifyTarget } from '../source';
import * as S from '../styles';

function useSettledTarget({ path, scope: rawScope }: Draft, blocked: boolean) {
  const scope = scopeOf(rawScope);
  const [settled, set] = useState({ path, scope });
  const ready = path === settled.path && scope === settled.scope;
  useEffect(() => {
    if (ready) return;
    const timer = window.setTimeout(() => {
      set({ path, scope });
    }, 200);
    return () => {
      window.clearTimeout(timer);
    };
  }, [path, scope, ready]);
  return ready && !blocked;
}

function useLines(path: string, version: number, range: ReturnType<typeof linesOf>) {
  const { start, end } = range ?? {};
  const load = useCallback(
    async (signal: AbortSignal) => {
      if (start && end) return preview(path, start, end, signal);
    },
    [path, start, end],
  );
  const initial = useResource(load, version, !!range);
  // An extension belongs only to the exact read that requested it.
  const [more, set] = useState<{ base: Preview; read: typeof load }>();
  const active = !!more && more.base === initial.data;
  const extra = useResource(more?.read ?? load, version, active);
  const { data, error } = active ? extra : initial;

  function expand() {
    if (initial.data && data)
      set({ base: initial.data, read: (signal) => extend(path, data, signal) });
  }

  return { data, error, expand };
}

function matchingTarget(draft: Draft, current?: Annotation) {
  if (current?.path === draft.path && scopeOf(current.scope) === scopeOf(draft.scope))
    return current;
}

function useWholeTarget(draft: Draft | undefined, version: number, same?: Annotation) {
  const { path, scope } = draft ?? {};
  const known = draft && sourceRevision(same?.source_revision);
  const load = useCallback(
    async (signal: AbortSignal) => {
      if (path && scope && scope !== 'lines') return verifyTarget(path, scope, signal);
    },
    [path, scope],
  );
  const { data, error } = useResource(load, version, !!draft && !known);
  const { revision, issue } = data ?? {};
  // Restoring the original target also changes the annotation revision.
  if (same && revision)
    return { error: `The ${scope} is available again. Retry to reload the annotation.` };
  return { revision: known ?? revision, issue, error };
}

export function usePreview(
  draft: Draft,
  version: number,
  current: Annotation | undefined,
  awaitingItem: boolean,
) {
  const invalidPath = pathError(draft);
  const issue = invalidPath ?? rangeError(draft);
  const range = linesOf(draft);
  const same = matchingTarget(draft, current);
  const unavailable = same?.unavailable;
  const enabled = useSettledTarget(draft, Boolean(issue ?? unavailable));
  const source = useLines(draft.path, version, enabled ? range : undefined);
  // On refresh, wait for the item's own digest before requesting a separate read.
  const whole = enabled && !range && !awaitingItem ? draft : undefined;
  const target = useWholeTarget(whole, version, same);
  const location = locationOf(draft);
  const revision = range ? source.data?.first.revision : target.revision;
  return {
    ...source,
    range,
    location,
    pathIssue: invalidPath ?? target.issue,
    issue,
    error: source.error ?? target.error,
    revision,
    awaitingItem,
    unavailable,
    ready: !!revision,
  };
}

type Props = {
  source: ReturnType<typeof usePreview>;
  refresh: () => void;
  pick?: (line: number, extend: boolean) => void;
};

export function Context({ source, refresh, pick }: Props) {
  const { data, issue, error, range, location, expand } = source;
  if (source.unavailable)
    return (
      <div>
        <code>{location}</code>
        <p>This note returns to Active when its source is restored.</p>
      </div>
    );
  if (pick && source.pathIssue) return null;
  const message = source.pathIssue ?? issue;
  if (message) return <small role="status">{message}</small>;
  if (!range)
    return (
      <S.Bar>
        <code>{location}</code>
        {!source.revision && !source.awaitingItem && (
          <Status label="Verifying target…" error={error} retry={refresh} />
        )}
      </S.Bar>
    );
  if (!data)
    return (
      <>
        <code>{location}</code>
        <Status label={progress.source} error={error} retry={refresh} />
      </>
    );
  const { first, last } = data;
  const { start, end } = range;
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
