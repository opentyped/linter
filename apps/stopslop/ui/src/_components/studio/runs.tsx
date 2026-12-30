import {
  Alert,
  Button,
  Dialog,
  DialogActions,
  DialogContent,
  DialogTitle,
  TextField,
} from '@mui/material';
import { useState } from 'react';

import { Loading, progress } from '@/_components/loading';
import { cancelRun, getRun, listRuns } from '@/api/http';
import { annotationsLink, workflowsLink } from '@/api/routes';

import { useRead, useRunAction } from './history';
import type { Run, RunSummary } from './model';
import { RunRequest } from './revise';
import { Reference } from './runs/evidence';
import { Apply, Diff } from './runs/output';
import { Stage, State } from './runs/stage';
import { Body, Entry, NumberTag } from './runs/styles';
import * as S from './styles';

type Select = (id: number) => void;

type Props = { id?: number; select: Select; onProjectChange: () => void };

function History({ rows, id, select }: { rows: RunSummary[]; id?: number; select: Select }) {
  const [query, search] = useState('');
  const term = query.trim().toLowerCase();
  const matches = rows.filter((row) =>
    [row.name, `#${row.id}`, row.status, row.mode, row.stage, row.request]
      .join(' ')
      .toLowerCase()
      .includes(term),
  );
  return (
    <>
      <TextField
        size="small"
        type="search"
        label="Find a run"
        value={query}
        onChange={(event) => {
          search(event.target.value);
        }}
      />
      <S.List>
        {matches.map((row) => (
          <S.Entry
            key={row.id}
            aria-current={row.id === id}
            onClick={() => {
              select(row.id);
            }}
          >
            <Entry>
              <span>
                {row.name} · {row.status}
              </span>
              <small>
                #{row.id} · {row.mode} · {row.completed}/{row.total}
              </small>
              <span>{row.request.trim() ? row.request : row.stage}</span>
              <small>
                {row.stage} · {new Date(row.started_at).toLocaleDateString()}
              </small>
            </Entry>
          </S.Entry>
        ))}
        {!matches.length && (term ? 'No matching runs' : 'No runs yet')}
      </S.List>
    </>
  );
}

type DetailProps = { run: Run; accept: (run: Run) => void };

function Cancel({ run, accept }: DetailProps) {
  const [open, show] = useState(false);
  const close = () => {
    show(false);
  };
  const { busy, error, submit } = useRunAction((result) => {
    accept(result);
    close();
  });
  return (
    <>
      <Button
        color="error"
        onClick={() => {
          show(true);
        }}
      >
        Cancel run
      </Button>
      <Dialog open={open} onClose={busy ? undefined : close}>
        <DialogTitle>
          Cancel {run.name} #{run.id}?
        </DialogTitle>
        <DialogContent>
          This stops work on the run. Unsubmitted changes in agent checkouts may be lost.
          {error && <Alert severity="error">{error}</Alert>}
        </DialogContent>
        <DialogActions>
          <Button onClick={close} disabled={busy}>
            Keep run
          </Button>
          <Button
            color="error"
            loading={busy}
            onClick={() => {
              void submit(() => cancelRun(run.id));
            }}
          >
            Confirm cancellation
          </Button>
        </DialogActions>
      </Dialog>
    </>
  );
}

function Detail({
  run,
  select,
  accept,
  revised,
}: DetailProps & { select: Select; revised: Select }) {
  const previous = run.previous_run;
  const active = run.stages.find((stage) => stage.status === 'active');
  const revisable =
    run.status !== 'active' || active?.assignments.some((item) => item.status === 'blocked');
  const focus = active ?? run.stages.at(-1);
  return (
    <>
      <S.Bar>
        <S.Actions>
          <h2>
            {run.name}
            <NumberTag>
              {' '}
              · #<code>{run.id}</code>
            </NumberTag>
          </h2>
          <State value={run.status} />
          <span>{run.mode}</span>
        </S.Actions>
        <Apply {...{ run, accept }} />
      </S.Bar>
      <S.Scroll>
        <Body>
          <S.Actions>
            <small>
              Started {new Date(run.started_at).toLocaleString()}
              {run.ended_at != null && ' · Ended ' + new Date(run.ended_at).toLocaleString()}
            </small>
            <Reference label="Baseline" value={run.baseline} />
          </S.Actions>
          {run.request && <div style={{ whiteSpace: 'pre-wrap' }}>{run.request}</div>}
          <S.Actions>
            <Diff label="Run" name={run.name} changes={{ run: run.id }} />
            <Button href={workflowsLink + '/' + encodeURIComponent(run.name)}>
              Current definition
            </Button>
            <Button href={annotationsLink(run.id)}>Annotations</Button>
            {previous != null && (
              <Button
                onClick={() => {
                  select(previous);
                }}
              >
                Previous run #{previous}
              </Button>
            )}
            {revisable && <RunRequest name={run.name} previous={run} select={revised} />}
            {['active', 'review'].includes(run.status) && <Cancel {...{ run, accept }} />}
          </S.Actions>
          {run.status === 'active' && (
            <div>
              Give each available group to a separate agent. Refresh status after submissions. The
              coordinator reviews all groups before the next stage.
            </div>
          )}
          {run.status === 'applied' && (
            <Alert severity="success">
              Changes were applied to the original checkout unstaged.
            </Alert>
          )}
          {run.stages.map((stage) => (
            <Stage key={stage.position} {...{ run, stage, accept }} expanded={stage === focus} />
          ))}
        </Body>
      </S.Scroll>
    </>
  );
}

export function Runs({ id, select, onProjectChange }: Props) {
  const [revision, bump] = useState(0);
  const list = useRead(listRuns, revision);
  const selected = id ?? list.data?.[0]?.id;
  const detail = useRead(getRun, selected, revision);

  function refresh(next = selected) {
    bump((value) => value + 1);
    if (next !== undefined && next !== id) select(next);
  }

  function changed(next: number) {
    refresh(next);
    onProjectChange();
  }

  return (
    <S.Root>
      <S.Side>
        <S.Actions>
          <strong>Run history</strong>
          <Button
            onClick={() => {
              refresh();
            }}
          >
            Refresh status
          </Button>
        </S.Actions>
        {list.data ? (
          <History rows={list.data} id={selected} select={select} />
        ) : list.error ? (
          <Alert severity="error">{list.error}</Alert>
        ) : (
          <Loading label={progress.runs} />
        )}
      </S.Side>
      <S.Main>
        {detail.data ? (
          <Detail
            key={detail.data.id}
            run={detail.data}
            select={select}
            revised={changed}
            accept={(run) => {
              changed(run.id);
            }}
          />
        ) : detail.error ? (
          <Alert severity="error">{detail.error}</Alert>
        ) : selected !== undefined ? (
          <Loading label={progress.run} />
        ) : (
          list.data && (
            <Body>
              <strong>Start a workflow to see its stages and results here.</strong>
              <S.Actions>
                <Button href={workflowsLink} variant="contained">
                  Choose a workflow
                </Button>
              </S.Actions>
            </Body>
          )
        )}
      </S.Main>
    </S.Root>
  );
}
