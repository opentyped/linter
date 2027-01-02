import { Alert, Button, DialogActions, DialogContent, DialogTitle } from '@mui/material';
import { type ReactNode, useCallback, useState } from 'react';

import { applyRun, approveRun, runDiff, runOutput, type Schema } from '@/api/http';
import { useResource } from '@/store/app';

import { DialogButton } from '../dialog-button';
import { useRunAction } from '../history';
import type { Artifact, Brief, Run } from '../model';
import { Actions } from '../styles';
import { outputLabel } from '../task';
import { readableName } from '../workflow';
import { Evidence, Reference } from './evidence';
import { type Continuation, parsePatch, Patch, PatchTools } from './patch';
import { Review, Stack } from './styles';

type Source = { outputs: [string, Artifact][] } | { changes: Schema['Changes'] };
type Cursor = { index: number; offset: number; start?: Continuation };
type Consent = { label: string; send: () => Promise<Run>; accept: (run: Run) => void };

type Props = {
  source: Source;
  title: string;
  children?: ReactNode;
  consent?: Consent;
  close: () => void;
};

function usePageRead(source: Source, { index, offset }: Cursor) {
  const entry = 'outputs' in source ? source.outputs[index] : undefined;
  const [version, retry] = useState(0);
  const read = useCallback(() => {
    if ('changes' in source) return runDiff({ ...source.changes, offset });
    if (!entry) return Promise.reject(new Error('No proposal outputs are available for review.'));
    return runOutput({ output: entry[1].id, offset });
  }, [source, entry, offset]);
  const { data, error } = useResource(read, version);
  return {
    entry,
    data,
    error,
    retry: () => {
      retry(version + 1);
    },
  };
}

function pagePatch(source: Source, cursor: Cursor, text?: string) {
  if (!text) return;
  if ('changes' in source) return parsePatch(text, !!source.changes.summary, cursor.start);
  if (source.outputs[cursor.index]?.[1].kind === 'patch')
    return parsePatch(text, false, cursor.start);
}

function usePage(source: Source) {
  // Offsets are byte positions returned by the server, not JS string lengths.
  const [trail, move] = useState<Cursor[]>([]);
  const cursor = trail.at(-1) ?? { index: 0, offset: 0 };
  const { index, offset } = cursor;
  const { entry, data, error, retry } = usePageRead(source, cursor);
  const patch = pagePatch(source, cursor, data?.text);
  const more = 'outputs' in source && index + 1 < source.outputs.length;
  const next = data?.next;
  const forward =
    next != null
      ? { index, offset: next, start: patch?.end }
      : more
        ? { index: index + 1, offset: 0 }
        : undefined;

  return {
    entry,
    patch,
    number: trail.length + 1,
    data,
    error,
    index,
    offset,
    retry,
    previous: trail.length
      ? () => {
          move(trail.slice(0, -1));
        }
      : undefined,
    advance:
      forward && data
        ? () => {
            move([...trail, forward]);
          }
        : undefined,
    last: !!data && !forward,
  };
}

type PageProps = { page: ReturnType<typeof usePage> };

function Content({ page, wrap }: PageProps & { wrap: boolean }) {
  const { entry, data, offset, patch } = page;
  if (page.error)
    return (
      <Alert severity="error" action={<Button onClick={page.retry}>Retry</Button>}>
        {page.error}
      </Alert>
    );
  if (!data) return <span role="status">Loading…</span>;
  if (!data.text) return <div>{entry ? 'Empty output' : 'No changes'}</div>;
  if (patch) return <Patch patch={patch} wrap={wrap} />;
  // A page boundary can split a Markdown block or a JSON value.
  const complete = offset === 0 && data.next == null ? entry?.[1] : undefined;
  return <Evidence text={data.text} output={complete} />;
}

function OutputPosition({
  page,
  total,
  proposal,
}: PageProps & { total: number; proposal: boolean }) {
  const { entry, index } = page;
  if (!entry) return null;
  const [label, output] = entry;
  return (
    <div>
      {proposal && <strong>{label}</strong>}
      {proposal && (
        <small>
          Output {index + 1} of {total} · #<code>{output.id}</code>
        </small>
      )}
      <details>
        <summary>
          <small>Output details</small>
        </summary>
        <Actions>
          <small>
            {!proposal && (
              <>
                #<code>{output.id}</code> ·{' '}
              </>
            )}
            {outputLabel(output.kind)} · {output.size} bytes
          </small>
          <Reference label="Object" value={output.object} />
        </Actions>
      </details>
    </div>
  );
}

function PageView({ page, source, proposal }: PageProps & { source: Source; proposal: boolean }) {
  const [wrap, setWrap] = useState(true);
  const { data, offset, patch } = page;
  const paged = page.number > 1 || data?.next != null;
  return (
    <>
      {'outputs' in source && (
        <OutputPosition page={page} total={source.outputs.length} proposal={proposal} />
      )}
      {(paged || patch) && (
        <Actions>
          {paged && (
            <small aria-live="polite">
              Page {page.number} · Byte offset {offset}
              {data?.next != null && `–${data.next - 1}`}
              {patch?.continued && ' · Continued line'}
            </small>
          )}
          {patch && <PatchTools patch={patch} wrap={wrap} setWrap={setWrap} />}
        </Actions>
      )}
      <Content key={page.number} page={page} wrap={wrap} />
    </>
  );
}

function Pages({ source, title, children, consent, close }: Props) {
  const page = usePage(source);
  const wide = 'changes' in source || page.entry?.[1].kind === 'patch';
  const { busy, error, submit } = useRunAction((run) => {
    consent?.accept(run);
    close();
  });
  return (
    <Review open fullWidth maxWidth={wide ? 'lg' : 'md'} onClose={busy ? undefined : close}>
      <DialogTitle>{title}</DialogTitle>
      <DialogContent dividers>
        <Stack style={{ gap: 8 }}>
          {children}
          <PageView page={page} source={source} proposal={!!consent} />
        </Stack>
      </DialogContent>
      {error && (
        <Alert severity="error">{error} Close and refresh status before trying again.</Alert>
      )}
      <DialogActions disableSpacing>
        <Button disabled={busy} onClick={close} sx={{ mr: 'auto' }}>
          Close
        </Button>
        <Navigation page={page} busy={busy} />
        {consent && (
          <Button
            loading={busy}
            disabled={!page.last || !!error}
            variant="contained"
            onClick={() => {
              void submit(consent.send);
            }}
          >
            {consent.label}
          </Button>
        )}
      </DialogActions>
    </Review>
  );
}

export function Output({
  output,
  label,
  title = readableName(output.name),
}: {
  output: Artifact;
  label?: string;
  title?: string;
}) {
  return (
    <DialogButton size="small" label={label ?? title}>
      {(close) => (
        <Pages title={title} source={{ outputs: [[output.name, output]] }} close={close} />
      )}
    </DialogButton>
  );
}

function Navigation({ page, busy }: PageProps & { busy: boolean }) {
  if (!page.previous && !page.advance) return null;
  return (
    <>
      <Button disabled={!page.previous || busy} onClick={page.previous}>
        Previous
      </Button>
      {page.advance && (
        <Button onClick={page.advance} variant="outlined">
          {page.data?.next != null ? 'Next page' : 'Next output'}
        </Button>
      )}
    </>
  );
}

export function ChangePages({ source }: { source: { changes: Schema['Changes'] } }) {
  const page = usePage(source);
  return (
    <Stack>
      <PageView page={page} source={source} proposal={false} />
      <Actions>
        <Navigation page={page} busy={false} />
      </Actions>
    </Stack>
  );
}

type ReviewProps = { run: Run; accept: (run: Run) => void };

export function Approve({ run, brief, accept }: ReviewProps & { brief: Brief }) {
  const { assignment, approval: digest } = brief;
  if (!digest) return null;
  const send = () => approveRun({ assignment, digest });
  return (
    <DialogButton variant="contained" label="Review proposal">
      {(close) => (
        <Pages
          key={digest}
          title={`Approve proposal · ${run.name}`}
          close={close}
          source={{ outputs: Object.entries(brief.inputs).sort((a, b) => a[1].id - b[1].id) }}
          consent={{ label: 'Approve exact proposal', send, accept }}
        >
          <strong>{brief.objective}</strong>
          {['start_new', 'start_existing'].includes(run.name) && (
            <Alert severity="info">
              Check the final Goal and complete architecture specification, including dependencies
              and exclusions. Applying changes requires a separate review.
            </Alert>
          )}
          {run.name === 'scope' && (
            <Alert severity="info">
              Approval covers guidance only. It never authorizes code removal.
            </Alert>
          )}
          <Actions>
            <span>Review all inputs before approving.</span>
            <Reference label="Proposal digest" value={digest} />
            <small>
              Run #<code>{run.id}</code>
            </small>
          </Actions>
        </Pages>
      )}
    </DialogButton>
  );
}

export function Apply({ run, accept }: ReviewProps) {
  const snapshot = run.stages.at(-1)?.snapshot;
  if (run.mode !== 'full' || run.status !== 'review' || !snapshot) return null;
  const send = () => applyRun({ run: run.id, snapshot });
  return (
    <DialogButton variant="contained" label="Review and apply">
      {(close) => (
        <Pages
          key={snapshot}
          title={`Apply changes · ${run.name}`}
          close={close}
          source={{ changes: { run: run.id, summary: false } }}
          consent={{ label: 'Apply unstaged', send, accept }}
        >
          <Actions>
            <small>
              Run #<code>{run.id}</code>
            </small>
            <Reference label="Baseline" value={run.baseline} />
            <Reference label="Final snapshot" value={snapshot} />
          </Actions>
          <Alert severity="info">
            Review the complete patch. Changes will be applied to your original checkout and left
            unstaged.
          </Alert>
        </Pages>
      )}
    </DialogButton>
  );
}
