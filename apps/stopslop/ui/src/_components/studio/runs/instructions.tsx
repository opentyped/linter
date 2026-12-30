import { Alert, Button, Dialog, DialogActions, DialogContent, DialogTitle } from '@mui/material';
import { useCallback, useState } from 'react';

import { previewRun, runBrief } from '@/api/http';
import { workflowTools as workflow } from '@/api/tools';
import { useResource } from '@/store/app';

import { DialogButton } from '../dialog-button';
import { type Assignment, type Brief, type Run, type StageState, taskInstructions } from '../model';
import { Actions } from '../styles';
import { ownerApproval, requiresApproval } from '../task';
import { coordinator } from '../workflow';
import { Approve, Output } from './output';
import { Stack, Text } from './styles';

type NameProps = { id: string; title?: string | null; position?: number; alias?: string };

export function RunName({ id, title, position, alias }: NameProps) {
  const name = title?.trim() ?? id;
  return (
    <>
      <strong>
        {position && `${position}. `}
        {name}
      </strong>
      {name !== id && <small> {id}</small>}
      {alias && alias !== id && <small> as {alias}</small>}
    </>
  );
}

export function Preview({ run, stage }: { run: number; stage: StageState }) {
  const [open, show] = useState(false);
  const load = useCallback(() => previewRun(run, stage.name), [run, stage.name]);
  const { data, error } = useResource(load, 0, open);
  const close = () => {
    show(false);
  };
  return (
    <>
      <Button
        size="small"
        onClick={() => {
          show(true);
        }}
      >
        Stage instructions
      </Button>
      <Dialog open={open} onClose={close} fullWidth maxWidth="md">
        <DialogTitle>
          Frozen instructions · <RunName id={stage.name} title={stage.title} />
        </DialogTitle>
        <DialogContent dividers>
          {data ? (
            <Stack>
              {data.scope}
              {data.assignments.map(({ group, objective, position, task, lessons }) => (
                <details key={`${group}:${position}`}>
                  <summary>
                    {group} ·{' '}
                    <RunName
                      id={task.id}
                      title={task.title}
                      position={position}
                      alias={
                        stage.assignments.find((item) => item.name === group)?.tasks[position - 1]
                          ?.alias
                      }
                    />
                  </summary>
                  {requiresApproval(task) && <strong>{ownerApproval}</strong>}
                  <p>{objective}</p>
                  <Text>
                    {[
                      task.description,
                      taskInstructions(task),
                      'Outputs',
                      JSON.stringify(task.outputs, null, 2),
                      ...lessons.map((skill) => skill.id + '\n' + skill.body),
                    ].join('\n\n')}
                  </Text>
                </details>
              ))}
            </Stack>
          ) : error ? (
            <Alert severity="error">{error}</Alert>
          ) : (
            'Loading instructions…'
          )}
        </DialogContent>
        <DialogActions>
          <Button onClick={close}>Close</Button>
        </DialogActions>
      </Dialog>
    </>
  );
}

type Props = { run: Run; stage: StageState; item: Assignment; accept: (run: Run) => void };

function harnessInstructions(brief: Brief, item: Assignment, stage: StageState) {
  const { coordination } = brief;
  const lines = [];
  if (
    item.role === coordinator.role &&
    (coordination?.strategy ?? stage.consolidation) === 'compare'
  ) {
    const selected = coordination?.selected ?? item.selected;
    const alternatives = coordination
      ? Object.keys(coordination.groups)
      : stage.assignments.filter((group) => group.role === 'group').map((group) => group.name);
    lines.push(
      selected
        ? `Keep the selected group "${selected}".`
        : `Review ${alternatives.join(', ')} before claiming. Pass the chosen group name as select.`,
    );
  }
  lines.push(
    `For run #${brief.run}, call ${workflow.claim} with assignment "${brief.assignment}" and ` +
      (item.agent ? `the same agent ${JSON.stringify(item.agent)}.` : 'a unique agent identity.'),
    `After claiming, start a fresh MCP session. Replace /project with the project root.\nmcp -C /project --assignment ${brief.assignment}`,
    'Keep this JSON brief private. Give the agent only the isolated delegate instructions. Restrict other tools and filesystem access separately.',
    item.context === 'blind'
      ? 'Keep the delegate isolated from the repository, prior discussions and sibling designs.'
      : 'Allow repository access only in the checkout returned by the claim, if any.',
    `After a blocker clears or conflicts are resolved, call ${workflow.claim} again with the same agent to resume.`,
    JSON.stringify(brief, null, 2),
  );
  return lines.join('\n\n');
}

// The scoped MCP brief can redact the request. Never paste the UI brief into a delegate session.
function delegateInstructions(item: Assignment) {
  const lines = [
    `Call ${workflow.brief} with no arguments. Follow the returned task and skills. Use ${workflow.output} only for inputs listed in the current brief.`,
  ];
  if (item.context === 'blind') {
    lines.push(
      'Use only the supplied requirements. Do not inspect source, prior discussions or sibling designs.',
    );
  } else if (item.context === 'report' && item.role !== coordinator.role) {
    lines.push('Work only from the supplied inputs without repository access.');
  } else {
    lines.push('Use only the assigned checkout, if provided. Project tools use it automatically.');
  }
  if (item.role === coordinator.role) {
    lines.push(
      'Check coordination.selected and coordination.omitted. Review every group’s outputs.',
      `Call ${workflow.diff} with run from the brief and assignment set to each group ID from coordination.groups.`,
      'If conflicts arise, resolve them in the coordinator checkout and ask the harness to resume before continuing.',
      `Verify the result. Call ${workflow.consolidate} with reviews keyed by every group name and a handoff containing decision, action and next.`,
    );
  } else {
    lines.push(
      `Call ${workflow.submit} with the current position and named outputs. Explain optional omissions. If blocked, send only position and blocked with the reason, then stop.`,
      `Check the verdict. If another task remains, call ${workflow.brief} again.`,
    );
  }
  lines.push('Leave approval and final application to the owner.');
  return lines.join('\n\n');
}

function Instructions({ title, text }: { title: string; text: string }) {
  const [feedback, report] = useState('');

  async function copy() {
    try {
      await navigator.clipboard.writeText(text);
      report('Copied');
    } catch {
      report('Copy unavailable. Select the instructions manually.');
    }
  }

  return (
    <>
      <Actions>
        <strong>{title}</strong>
        <Button
          size="small"
          variant="outlined"
          onClick={() => {
            void copy();
          }}
        >
          Copy {title.toLowerCase()} instructions
        </Button>
        <span role="status">{feedback}</span>
      </Actions>
      <Text tabIndex={0}>{text}</Text>
    </>
  );
}

function Delegate({ brief, item, stage }: Pick<Props, 'item' | 'stage'> & { brief: Brief }) {
  return (
    <DialogButton label="Agent instructions" size="small" variant="outlined">
      {(close) => (
        <Dialog open fullWidth maxWidth="md" onClose={close}>
          <DialogTitle>
            {item.name} ·{' '}
            <RunName
              id={brief.task.id}
              title={brief.task.title}
              alias={item.tasks[brief.position - 1]?.alias}
            />
          </DialogTitle>
          <DialogContent dividers>
            <Stack>
              <Instructions
                title="Trusted harness"
                text={harnessInstructions(brief, item, stage)}
              />
              {Object.entries(brief.coordination?.omitted ?? {}).map(([name, reason]) => (
                <div key={name}>
                  <strong>Omitted · {name}</strong> — {reason}
                </div>
              ))}
              <Actions>
                {Object.entries(brief.inputs).map(([label, output]) => (
                  <Output key={label} {...{ label, output }} />
                ))}
              </Actions>
              <Instructions title="Isolated delegate" text={delegateInstructions(item)} />
            </Stack>
          </DialogContent>
          <DialogActions>
            <Button onClick={close}>Close</Button>
          </DialogActions>
        </Dialog>
      )}
    </DialogButton>
  );
}

function matches(brief: Brief, run: Run, stage: StageState, item: Assignment) {
  const task = item.tasks.find((row) => row.attempts.at(-1)?.verdict !== 'passed');
  return (
    brief.assignment === item.id &&
    brief.run === run.id &&
    brief.stage === stage.name &&
    brief.position === task?.position &&
    brief.task.id === task.task
  );
}

export function Next({ run, stage, item, accept }: Props) {
  const load = useCallback(() => runBrief(item.id), [item.id]);
  const { data: brief, error } = useResource(load, 0);
  if (!brief)
    return error ? <Alert severity="error">{error}</Alert> : <small>Loading brief…</small>;
  if (!matches(brief, run, stage, item)) {
    return <Alert severity="warning">Assignment changed. Refresh run status.</Alert>;
  }
  if (brief.approval || requiresApproval(brief.task)) {
    if (!brief.approval?.trim() || !['ready', 'active', 'blocked'].includes(item.status))
      return <Alert severity="warning">Approval is unavailable. Refresh run status.</Alert>;
    return (
      <>
        <strong>{ownerApproval}</strong>
        <Approve {...{ brief, run, accept }} />
      </>
    );
  }
  return (
    <>
      {brief.conflicts.length > 0 && (
        <Alert severity="warning">Resolve conflicts in {brief.conflicts.join(', ')}</Alert>
      )}
      <Actions>
        <Delegate {...{ brief, item, stage }} />
      </Actions>
    </>
  );
}
