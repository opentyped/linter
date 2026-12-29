import Alert from '@mui/material/Alert';
import Button from '@mui/material/Button';
import type { Ref } from 'react';

import { chooseWorkflow, Studio } from '@/_components/studio';
import type { View } from '@/_components/studio/library';
import { runLink, validId, workflowsLink } from '@/_components/studio/model';
import { draftGuard, useReplace, useRoute, workflowView } from '@/route';

function entry(target: string) {
  if (target === 'tasks/' || target === 'runs/') return { view: workflowView(target) };
  const run = /^(?:runs\/|run:)([1-9]\d*)$/.exec(target);
  if (run && Number.isSafeInteger(Number(run[1])))
    return { view: 'run' as const, id: Number(run[1]) };
  if (target.startsWith('tasks/')) {
    const id = target.slice('tasks/'.length);
    if (validId(id, 'task')) return { view: 'task' as const, id };
  }
  if (validId(target, 'workflow')) return { view: 'workflow' as const, id: target };
}

function selectionPath({ view, id }: { view: string; id?: string | number }) {
  if (view === 'task') return typeof id === 'string' ? '/workflows/tasks/' + id : '/tasks';
  if (view === 'run') return typeof id === 'number' ? runLink(id).slice(1) : '/runs';
  return workflowsLink.slice(1) + (id ? `/${id}` : '');
}

export default function Workflows({
  onProjectChange,
  switchView,
}: {
  onProjectChange: () => void;
  switchView: Ref<(view: View) => void>;
}) {
  const { detail: target } = useRoute();
  const replace = useReplace();
  const selection = entry(target);
  if (target && !selection)
    return (
      <Alert severity="warning" action={<Button href={workflowsLink}>{chooseWorkflow}</Button>}>
        Invalid workflow link. Check the workflow name, task ID or run number.
      </Alert>
    );
  return (
    <Studio
      guard={draftGuard}
      entry={selection}
      switchView={switchView}
      onSelection={(next) => {
        replace(selectionPath(next));
      }}
      onProjectChange={onProjectChange}
      views={['workflow', 'task', 'run']}
    />
  );
}
