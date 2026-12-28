import styled from '@emotion/styled';
import Close from '@mui/icons-material/Close';
import Code from '@mui/icons-material/Code';
import Button from '@mui/material/Button';
import Dialog from '@mui/material/Dialog';
import DialogContent from '@mui/material/DialogContent';
import DialogTitle from '@mui/material/DialogTitle';
import IconButton from '@mui/material/IconButton';
import useMediaQuery from '@mui/material/useMediaQuery';
import { lazy, Suspense, useCallback, useContext, useRef, useState } from 'react';

import type { Problem } from '@/api';
import { canPreview, type Located, locationOf, sourceContext } from '@/api/findings';
import { documentLink } from '@/api/routes';
import { annotateLink } from '@/api/routes';
import { ProjectVersion, useResource } from '@/store/app';

import { Loading, progress } from './loading';
import { Status } from './status';

const Source = lazy(() => import('./source'));

// Rechecking replaces the trigger. Both pages keep their search field while loading.
export function useRecheck(reload: () => void) {
  const page = useRef<HTMLDivElement>(null);

  function recheck() {
    reload();
    requestAnimationFrame(() => {
      if (document.activeElement === document.body) {
        page.current?.querySelector<HTMLInputElement>('input[type="search"]')?.focus();
      }
    });
  }

  return { page, recheck };
}

function Message({ problem }: { problem: Problem }) {
  const id = problem.document;
  if (problem.rule === 'docs' && problem.line === null && id) {
    return (
      <>
        <Firm>Review required</Firm> This file changed since{' '}
        <a href={documentLink(id)} aria-label={`Review ${id}`}>
          {id}
        </a>{' '}
        was saved.
      </>
    );
  }
  if (!problem.firm) return problem.message;
  return (
    <>
      <Firm>Cannot suppress</Firm> {problem.message}
    </>
  );
}

type Props = { problem: Problem; recheck: () => void; showLocation?: boolean };

export function FindingMessage({ problem, recheck, showLocation }: Props) {
  const [open, setOpen] = useState(false);
  const { message, firm } = problem;
  const text = <Message problem={problem} />;
  if (!canPreview(problem)) return text;

  const target = locationOf(problem);

  function close() {
    setOpen(false);
  }

  return (
    <>
      <Trigger
        type="button"
        aria-haspopup="dialog"
        aria-label={`View code at ${target}. ${firm ? 'Cannot suppress. ' : ''}${message}`}
        onClick={() => {
          setOpen(true);
        }}
      >
        <span>
          {showLocation && <code>{target}</code>}
          {text}
        </span>
        <Code fontSize="small" />
      </Trigger>
      {open && <Preview {...{ target, problem, recheck, close }} />}
    </>
  );
}

type PreviewProps = { problem: Located; target: string; recheck: () => void; close: () => void };

function Preview({ target, problem, recheck, close }: PreviewProps) {
  const compact = useMediaQuery('(max-width: 600px)');
  const read = useCallback((signal: AbortSignal) => sourceContext(problem, signal), [problem]);
  const { data, error } = useResource(read, useContext(ProjectVersion));

  function refresh() {
    close();
    recheck();
  }

  return (
    <Dialog
      open
      fullScreen={compact}
      fullWidth
      maxWidth="md"
      onClose={close}
      aria-label={`Code at ${target}`}
    >
      <DialogTitle>
        <Location>
          <code>{target}</code>
          {data && (
            <Button href={annotateLink(problem.path, problem.line, problem.line, data.revision)}>
              Annotate
            </Button>
          )}
          <IconButton size="small" aria-label="Close preview" onClick={close}>
            <Close fontSize="small" />
          </IconButton>
        </Location>
      </DialogTitle>
      <DialogContent>
        <Description>
          <code>{problem.rule}</code> <Message problem={problem} />
        </Description>
        <Suspense fallback={<Loading label={progress.source} />}>
          {data ? (
            <Source item={data} />
          ) : (
            <Status label={progress.source} error={error} retry={refresh} retryLabel="Recheck" />
          )}
        </Suspense>
        {problem.hint && <Hint>{problem.hint}</Hint>}
      </DialogContent>
    </Dialog>
  );
}

const Trigger = styled.button`
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  width: 100%;
  text-align: left;
  font: inherit;
  color: inherit;
  background: none;
  border: 0;
  padding: 0;
  cursor: pointer;
  code {
    display: block;
    overflow-wrap: anywhere;
  }
  svg {
    flex: none;
    color: var(--soft);
  }
  &:hover,
  &:focus-visible,
  &:hover svg {
    color: var(--accent);
  }
`;

const Location = styled.span`
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  overflow-wrap: anywhere;
  font-size: 13px;
  code {
    margin-right: auto;
  }
`;

const Description = styled.p`
  margin-bottom: 12px;
  overflow-wrap: anywhere;
  code {
    color: var(--accent);
    font-weight: 600;
    margin-right: 6px;
  }
`;

const Hint = styled.p`
  margin-top: 12px;
  color: var(--soft);
  overflow-wrap: anywhere;
`;

const Firm = styled.strong`
  white-space: nowrap;
  padding: 0 5px;
  border: 1px solid var(--critical);
  border-radius: 4px;
  font-size: 11px;
  font-weight: 600;
`;
