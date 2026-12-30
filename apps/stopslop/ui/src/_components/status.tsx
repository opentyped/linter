import Alert from '@mui/material/Alert';
import Button from '@mui/material/Button';

import type { getArchitecture, Schema } from '@/api/http';
import { loadError, type Resource } from '@/store/app';

import { Loading, type LoadingLabel } from './loading';

export const unassigned = 'Unassigned';

export const scrollable = 'scrollable';

export const draftActions = { keep: 'Keep editing my draft', discard: 'Discard draft' };

export type SpecNode = Schema['SpecNode'];

export type Architecture = Awaited<ReturnType<typeof getArchitecture>>;

type Props = { error?: string; label?: LoadingLabel; retry?: () => void; retryLabel?: string };

export function Status({ error, label = 'Loading data…', retry, retryLabel = 'Retry' }: Props) {
  if (error === undefined) return <Loading label={label} />;
  return (
    <Alert severity="warning" action={retry && <Button onClick={retry}>{retryLabel}</Button>}>
      {loadError(error)}
    </Alert>
  );
}

export function unavailable(arch: Resource<Architecture>) {
  if (!arch.data) return arch.error;
  if (!arch.data.spec.trim())
    return 'No stopslop.spec found. Add a specification and lock it to see layers and issues.';
  if (!arch.data.locked) return 'Lock stopslop.spec to see layers and issues.';
}
