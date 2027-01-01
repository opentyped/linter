import { Alert, Button, DialogActions, DialogContent, DialogTitle } from '@mui/material';
import { useCallback, useState } from 'react';

import { runBrief } from '@/api/http';
import { workflowTools as workflow } from '@/api/tools';
import { useResource } from '@/store/app';

import { DialogButton } from '../dialog-button';
import { pendingTask } from '../history';
import { AgentInstructions } from '../instructions';
import { type Assignment, type Brief, type Run, type StageState } from '../model';
import { Actions } from '../styles';
import { agentLabel, changedAssignment, ownerApproval, requiresApproval } from '../task';
import { coordinator, readableName } from '../workflow';
import { Approve, Output } from './output';
import { Review, Stack, Text } from './styles';

type Props = { run: Run; stage: StageState; item: Assignment; accept: (run: Run) => void };

function reviewInstructions(brief: Brief, item: Assignment, stage: StageState) {
  const { coordination } = brief;
  const lines = [];
  if ((coordination?.strategy ?? stage.consolidation) === 'compare') {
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
    'Review the groups yourself in the main session.',
    `Call ${workflow.claim} with assignment "${brief.assignment}" and ${item.agent ? `the same agent "${item.agent}"` : 'your agent name'}.`,
    `Read the group results and resolve any conflicts. Submit one review per group and a handoff with ${workflow.consolidate}.`,
  );
  return lines.join('\n\n');
}

function harnessInstructions(brief: Brief, item: Assignment, stage: StageState) {
  if (item.role === coordinator.role) return reviewInstructions(brief, item, stage);
  const lines = [];
  lines.push(
    `For run #${brief.run}, call ${workflow.claim} with assignment "${brief.assignment}" and ` +
      (item.agent ? `the same agent ${JSON.stringify(item.agent)}.` : 'a unique agent identity.'),
    `After claiming, start a fresh MCP session. Replace /project with the project root.\nmcp -C /project --assignment ${brief.assignment}`,
    'Give the delegate the returned Markdown. Restrict its tools and filesystem access separately.',
    item.context === 'blind'
      ? 'Keep the delegate isolated from the repository, prior discussions and sibling designs.'
      : 'Allow repository access only in the checkout returned by the claim, if any.',
    `After a blocker clears or conflicts are resolved, call ${workflow.claim} again with the same agent to resume.`,
  );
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

function Inputs({ inputs }: Pick<Brief, 'inputs'>) {
  const [index, choose] = useState(0);
  const items = Object.entries(inputs).map(([key, output]) => ({
    key,
    output,
    title: key.split('.').map(readableName).join(' / '),
  }));
  const selected = items[index];
  if (!selected) return null;
  return (
    <details>
      <summary>Open inputs ({items.length})</summary>
      <Actions>
        <select
          aria-label="Assignment input"
          value={index}
          style={{ flex: '1 1 200px', minWidth: 0, maxWidth: '100%' }}
          onChange={(event) => {
            choose(Number(event.target.value));
          }}
        >
          {items.map(({ key, title, output }, i) => (
            <option key={key} value={i} title={key}>
              {title} · #{output.id}
            </option>
          ))}
        </select>
        <Output label="Open input" title={selected.title} output={selected.output} />
      </Actions>
    </details>
  );
}

function Delegate({ brief, item, stage }: Pick<Props, 'item' | 'stage'> & { brief: Brief }) {
  return (
    <DialogButton label={agentLabel} size="small" variant="outlined">
      {(close) => (
        <Review open fullWidth maxWidth="md" onClose={close}>
          <DialogTitle>
            {stage.title ?? readableName(brief.stage)}
            {item.role === coordinator.role
              ? ' · ' + coordinator.label
              : stage.assignments.filter((entry) => entry.role === 'group').length > 1 &&
                ' · ' + readableName(item.name)}
          </DialogTitle>
          <DialogContent dividers data-document>
            <AgentInstructions
              assignment={brief.assignment}
              position={brief.position}
              task={brief.task.id}
            >
              <Stack>
                <Inputs inputs={brief.inputs} />
                <details>
                  <summary>Handoff setup</summary>
                  <Instructions
                    title="Trusted harness"
                    text={harnessInstructions(brief, item, stage)}
                  />
                </details>
              </Stack>
            </AgentInstructions>
          </DialogContent>
          <DialogActions>
            <Button onClick={close}>Close</Button>
          </DialogActions>
        </Review>
      )}
    </DialogButton>
  );
}

function matches(brief: Brief, run: Run, stage: StageState, item: Assignment) {
  const task = pendingTask(item);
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
    return <Alert severity="warning">{changedAssignment}</Alert>;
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
