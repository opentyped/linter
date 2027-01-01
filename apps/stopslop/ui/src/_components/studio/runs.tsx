import InfoOutlined from '@mui/icons-material/InfoOutlined';
import Refresh from '@mui/icons-material/Refresh';
import {
  Alert,
  Button,
  Dialog,
  DialogActions,
  DialogContent,
  DialogTitle,
  IconButton,
  TextField,
  Tooltip,
} from '@mui/material';
import { useId, useState } from 'react';

import { Loading, progress } from '@/_components/loading';
import { cancelRun, getRun, listRuns } from '@/api/http';
import { annotationsLink, workflowsLink } from '@/api/routes';
import { completedStages } from '@/api/tools';

import { focusStage, useRead, useRunAction } from './history';
import type { Run, RunSummary } from './model';
import { Reference } from './runs/evidence';
import { Apply } from './runs/output';
import { ReviewActions } from './runs/review';
import { Stage, State } from './runs/stage';
import { Body, Entry, Metadata, Progress, RequestText, Stages } from './runs/styles';
import * as S from './styles';
import { readableName } from './workflow';

type Select = (id: number) => void;

type Props = { id?: number; select: Select; onProjectChange: () => void };

function RunRow({ row, selected, select }: { row: RunSummary; selected: boolean; select: Select }) {
  const started = new Date(row.started_at);
  const title = [`#${row.id}`, row.mode, readableName(row.stage), started.toLocaleString()]
    .filter(Boolean)
    .join(' · ');
  return (
    <Tooltip describeChild title={title} placement="right" enterDelay={500}>
      <S.Entry
        aria-current={selected}
        onClick={() => {
          select(row.id);
        }}
      >
        <Entry>
          <strong>{readableName(row.name)}</strong>
          <State value={row.status} />
          <span>{row.request.trim() || readableName(row.stage)}</span>
          <small>
            {started.toLocaleDateString(undefined, { month: 'short', day: 'numeric' })}
            {' · '}
            {started.toLocaleTimeString(undefined, { hour: 'numeric', minute: '2-digit' })}
            {row.total > 0 && (
              <>
                {' '}
                · {row.completed}/{row.total} {row.total === 1 ? 'stage' : 'stages'}
              </>
            )}
          </small>
        </Entry>
      </S.Entry>
    </Tooltip>
  );
}

function History({ rows, id, select }: { rows: RunSummary[]; id?: number; select: Select }) {
  const [query, search] = useState('');
  if (!rows.length) return null;
  const term = query.trim().toLowerCase();
  const matches = rows.filter((row) =>
    [
      row.name,
      readableName(row.name),
      `#${row.id}`,
      row.status,
      row.mode,
      row.stage,
      readableName(row.stage),
      row.request,
    ]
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
          <RunRow key={row.id} row={row} selected={row.id === id} select={select} />
        ))}
        {!matches.length && 'No matching runs'}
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

function Request({ text }: { text: string }) {
  const [full, expand] = useState(false);
  const short = text.replace(/\s+/gu, ' ').trim();
  if (!short) return null;
  const long = short.length > 200;
  return (
    <RequestText>
      {long && !full ? short.slice(0, 200).replace(/\s+\S*$/u, '') + '…' : text.trim()}
      {long && (
        <Button
          size="small"
          aria-expanded={full}
          onClick={() => {
            expand(!full);
          }}
        >
          {full ? 'Show less' : 'Full request'}
        </Button>
      )}
    </RequestText>
  );
}

type Selection = DetailProps & { select: Select };

function RunDetails({ run, select, accept }: Selection) {
  const previous = run.previous_run;
  return (
    <Metadata>
      <S.Actions>
        <span>
          Run <code>#{run.id}</code> · {run.mode}
        </span>
        <span>Started {new Date(run.started_at).toLocaleString()}</span>
        {run.ended_at != null && <span>Ended {new Date(run.ended_at).toLocaleString()}</span>}
        <Reference label="Baseline" value={run.baseline} />
      </S.Actions>
      <S.Actions>
        <Button size="small" href={workflowsLink + '/' + encodeURIComponent(run.name)}>
          Current definition
        </Button>
        <Button size="small" href={annotationsLink(run.id)}>
          Annotations
        </Button>
        {previous != null && (
          <Button
            size="small"
            onClick={() => {
              select(previous);
            }}
          >
            Previous run #{previous}
          </Button>
        )}
        {['active', 'review'].includes(run.status) && <Cancel {...{ run, accept }} />}
      </S.Actions>
    </Metadata>
  );
}

function Timeline({ run, accept }: DetailProps) {
  const { stages } = run;
  const focus = focusStage(run);
  if (!focus) return null;
  const completed = stages.filter((stage) =>
    ['complete', 'unchanged'].includes(stage.status),
  ).length;
  return (
    <>
      <Progress>
        <span>
          Stage {focus.position} of {stages.length}
        </span>
        <progress value={completed} max={stages.length} aria-label={completedStages} />
      </Progress>
      <Stage key={focus.position} run={run} stage={focus} accept={accept} expanded />
      {stages.length > 1 && (
        <Stages>
          <summary>Other stages ({stages.length - 1})</summary>
          {stages
            .filter((stage) => stage !== focus)
            .map((stage) => (
              <Stage key={stage.position} {...{ run, stage, accept }} expanded={false} />
            ))}
        </Stages>
      )}
    </>
  );
}

const detailsLabel = 'Run details';
const refreshLabel = 'Refresh status';

function Detail(props: Selection) {
  const { run, accept } = props;
  const [details, show] = useState(false);
  const panel = useId();
  return (
    <>
      <S.Bar>
        <S.Actions>
          <h2>{readableName(run.name)}</h2>
          <State value={run.status} />
          <Tooltip title={detailsLabel}>
            <IconButton
              size="small"
              aria-label={detailsLabel}
              aria-expanded={details}
              aria-controls={panel}
              onClick={() => {
                show(!details);
              }}
            >
              <InfoOutlined fontSize="small" />
            </IconButton>
          </Tooltip>
        </S.Actions>
        <S.Actions>
          <ReviewActions run={run} />
          <Apply {...{ run, accept }} />
        </S.Actions>
      </S.Bar>
      <S.Scroll>
        <Body>
          <div role="region" aria-label={detailsLabel} id={panel} hidden={!details}>
            <RunDetails {...props} />
          </div>
          <Request text={run.request} />
          {run.status === 'applied' && (
            <Alert severity="success">
              Changes were applied to the original checkout unstaged.
            </Alert>
          )}
          <Timeline {...{ run, accept }} />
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
    <S.Root data-catalog="run">
      <S.Side>
        <S.Actions>
          <strong>Run history</strong>
          <Tooltip title={refreshLabel}>
            <IconButton
              aria-label={refreshLabel}
              size="small"
              onClick={() => {
                refresh();
              }}
              sx={{ ml: 'auto' }}
            >
              <Refresh fontSize="small" />
            </IconButton>
          </Tooltip>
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
              <strong>No runs yet</strong>
              <p>Ask your agent to run a workflow. Its stages and results will appear here.</p>
              <S.Actions>
                <Button href={workflowsLink} variant="contained">
                  Browse workflows
                </Button>
              </S.Actions>
            </Body>
          )
        )}
      </S.Main>
    </S.Root>
  );
}
