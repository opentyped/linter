import styled from '@emotion/styled';
import CircularProgress from '@mui/material/CircularProgress';

export type LoadingLabel = `${string}…`;

export const progress = {
  annotation: 'Loading annotation…',
  annotationSearch: 'Searching annotations…',
  catalog: 'Loading catalog…',
  catalogSearch: 'Searching catalog…',
  documents: 'Loading documents…',
  documentSearch: 'Searching documents…',
  files: 'Loading files…',
  issues: 'Checking issues…',
  run: 'Loading run…',
  runs: 'Loading runs…',
  source: 'Loading source…',
  tools: 'Loading tools…',
} as const satisfies Record<string, LoadingLabel>;

export const runLabels = {
  start: 'Starting workflow…',
  mark: 'Saving progress…',
  apply: 'Applying specification…',
  status: progress.run,
} as const satisfies Record<string, LoadingLabel>;

type Props = { label: LoadingLabel; inline?: boolean };

/** The text announces the operation. The circle is purely visual. */
export function Loading({ label, inline = false }: Props) {
  return (
    <Message role="status" data-inline={inline}>
      <CircularProgress aria-hidden="true" color="inherit" size={16} />
      {label}
    </Message>
  );
}

const Message = styled.span`
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 8px;
  min-width: 0;
  max-width: 100%;
  overflow-wrap: anywhere;
  white-space: normal;
  min-height: 100%;
  padding: 16px;
  color: var(--soft);
  font-size: 13px;
  font-weight: 400;
  line-height: 1.45;
  text-transform: none;

  &[data-inline='true'] {
    display: inline-flex;
    min-height: 0;
    padding: 0;
    vertical-align: middle;
  }

  .MuiCircularProgress-root {
    flex: none;
  }

  @media (prefers-reduced-motion: reduce) {
    .MuiCircularProgress-root,
    .MuiCircularProgress-circle {
      animation: none;
    }
  }
`;
