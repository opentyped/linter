import Alert from '@mui/material/Alert';
import Button from '@mui/material/Button';

import { chooseWorkflow, Studio } from '@/_components/studio';
import { runLink, validId, workflowsLink } from '@/_components/studio/model';
import { draftGuard, useReplace } from '@/route';

function entry(target: string) {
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
  if (view === 'task' && typeof id === 'string') return '/workflows/tasks/' + id;
  const hash =
    view === 'run' && typeof id === 'number'
      ? runLink(id)
      : view === 'workflow' && id
        ? `${workflowsLink}/${id}`
        : workflowsLink;
  return hash.slice(1);
}

export default function Workflows({
  target,
  onProjectChange,
}: {
  target: string;
  onProjectChange: () => void;
}) {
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
      onSelection={(next) => {
        replace(selectionPath(next));
      }}
      onProjectChange={onProjectChange}
      views={['workflow', 'task', 'run']}
    />
  );
}
