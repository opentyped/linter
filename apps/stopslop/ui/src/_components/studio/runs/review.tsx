import DescriptionOutlined from '@mui/icons-material/DescriptionOutlined';
import DifferenceOutlined from '@mui/icons-material/DifferenceOutlined';
import {
  Alert,
  Button,
  DialogActions,
  DialogContent,
  DialogTitle,
  IconButton,
  Tooltip,
} from '@mui/material';
import { useCallback, useState } from 'react';

import { previewRun, type Schema } from '@/api/http';
import { allAcceptedStages } from '@/api/tools';
import { useResource } from '@/store/app';

import { focusStage, liveAssignment, pendingTask } from '../history';
import { StageTasks } from '../instructions';
import type { Assignment, Run, StageState } from '../model';
import { Actions } from '../styles';
import { instructionsLabel } from '../task';
import { coordinator, readableName } from '../workflow';
import { ChangePages } from './output';
import { Review } from './styles';

type Props = { run: Run; stage?: StageState; item?: Assignment };
type View = typeof instructionsLabel | 'Diff' | 'Files';

function currentTask(stage: StageState, preview: Schema['StagePreview']) {
  const active = stage.assignments.find(liveAssignment);
  const pending = active && pendingTask(active);
  const index = preview.assignments.findIndex(
    (entry) => entry.group === active?.name && entry.position === pending?.position,
  );
  return Math.max(index, 0);
}

type PreviewProps = {
  run: Run;
  stage: StageState;
  task?: number;
  select: (index: number) => void;
};

function Frozen({ run, stage, task, select }: PreviewProps) {
  const [attempt, retry] = useState(0);
  const read = useCallback(() => previewRun(run.id, stage.name), [run.id, stage.name]);
  const { data, error } = useResource(read, attempt);
  if (error)
    return (
      <Alert
        severity="error"
        action={
          <Button
            onClick={() => {
              retry(attempt + 1);
            }}
          >
            Retry
          </Button>
        }
      >
        {error}
      </Alert>
    );
  if (!data) return <span role="status">Loading instructions…</span>;
  if (!data.assignments.length) return <div>{data.scope}</div>;
  return (
    <StageTasks
      data={data}
      initial={task ?? currentTask(stage, data)}
      onSelect={select}
      current={(entry) => {
        if (run.status !== 'active' || stage.status !== 'active') return;
        const item = stage.assignments.find((row) => row.name === entry.group);
        if (!item || !liveAssignment(item)) return;
        const pending = pendingTask(item);
        if (pending?.position === entry.position && pending.task === entry.task.id) return item.id;
      }}
    />
  );
}

function scopeLabel({ item, stage, run }: Props) {
  return item?.name ?? stage?.name ?? run.name;
}

function labelFor({ item, stage }: Props) {
  if (item) return item.role === coordinator.role ? coordinator.label : 'Group';
  return stage ? 'Stage' : 'Run';
}

function ReviewButton({
  label,
  icon: Icon,
  show,
}: {
  label: string;
  icon?: typeof DifferenceOutlined;
  show: () => void;
}) {
  if (!Icon)
    return (
      <Button size="small" variant="outlined" onClick={show}>
        {label}
      </Button>
    );
  return (
    <Tooltip title={label}>
      <IconButton size="small" aria-label={label} onClick={show}>
        <Icon fontSize="small" />
      </IconButton>
    </Tooltip>
  );
}

export function ReviewActions(props: Props) {
  const { run, stage, item } = props;
  const [view, open] = useState<View>();
  const label = labelFor(props);
  const scope = scopeLabel(props);
  return (
    <Actions role="group" aria-label={label + ' review · ' + scope}>
      {!item && run.stages.length > 0 && (
        <ReviewButton
          label={stage ? 'Stage instructions' : instructionsLabel}
          icon={stage && DescriptionOutlined}
          show={() => {
            open(instructionsLabel);
          }}
        />
      )}
      {(!stage || (item ?? stage).snapshot) && (
        <ReviewButton
          label={label + ' diff'}
          icon={stage && DifferenceOutlined}
          show={() => {
            open('Diff');
          }}
        />
      )}
      {view && (
        <Reader
          key={run.id}
          {...props}
          initial={view}
          close={() => {
            open(undefined);
          }}
        />
      )}
    </Actions>
  );
}

type ControlsProps = {
  run: Run;
  selected?: StageState;
  group: boolean;
  view: View;
  setView: (value: View) => void;
  choose: (stage?: StageState) => void;
};

function Controls({ run, selected, group, view, setView, choose }: ControlsProps) {
  const options: View[] =
    group || !run.stages.length ? ['Diff', 'Files'] : [instructionsLabel, 'Diff', 'Files'];
  return (
    <Actions style={{ padding: '0 16px 8px' }}>
      <Actions role="group" aria-label="Review view">
        {options.map((option) => (
          <Button
            key={option}
            size="small"
            aria-pressed={option === view}
            variant={option === view ? 'contained' : 'text'}
            onClick={() => {
              setView(option);
            }}
          >
            {option}
          </Button>
        ))}
      </Actions>
      {!group && (
        <select
          aria-label="Review stage"
          style={{ maxWidth: '100%' }}
          value={selected?.position ?? ''}
          onChange={(event) => {
            choose(run.stages.find((row) => row.position === Number(event.target.value)));
          }}
        >
          {view !== instructionsLabel && <option value="">{allAcceptedStages}</option>}
          {run.stages.map((row) => (
            <option key={row.position} value={row.position}>
              {row.position}. {row.title ?? readableName(row.name)}
            </option>
          ))}
        </select>
      )}
    </Actions>
  );
}

function Changes({ run, item, stage, summary }: Props & { summary: boolean }) {
  if (!item && stage && !stage.snapshot) return <div>This stage has no accepted changes yet.</div>;
  const scope = item ? { assignment: item.id } : { stage: stage?.position };
  return (
    <ChangePages
      key={String(stage?.position) + String(summary)}
      source={{ changes: { run: run.id, ...scope, summary } }}
    />
  );
}

function Reader({
  run,
  stage,
  item,
  initial,
  close,
}: Props & { initial: View; close: () => void }) {
  const [view, setView] = useState(initial);
  const [selected, choose] = useState(stage);
  const [task, select] = useState<number>();
  const instructions = view === instructionsLabel;
  const active = selected ?? focusStage(run);
  return (
    <Review open fullWidth maxWidth="lg" onClose={close}>
      <DialogTitle>
        {readableName(item?.name ?? run.name)} · {view}
      </DialogTitle>
      <Controls
        run={run}
        group={!!item}
        view={view}
        selected={instructions ? active : selected}
        setView={setView}
        choose={(row) => {
          choose(row);
          select(undefined);
        }}
      />
      <DialogContent dividers data-document={instructions || undefined}>
        {instructions && active ? (
          <Frozen key={active.position} run={run} stage={active} task={task} select={select} />
        ) : (
          <Changes run={run} stage={selected} item={item} summary={view === 'Files'} />
        )}
      </DialogContent>
      <DialogActions>
        <Button onClick={close}>Close</Button>
      </DialogActions>
    </Review>
  );
}
