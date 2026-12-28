import styled from '@emotion/styled';
import Button from '@mui/material/Button';

import type { Problem } from '@/api';
import type { Resource } from '@/store/app';

import { runLink } from '../api/routes';
import { Loading } from './loading';
import type { Architecture } from './status';

export const Lineup = styled.div`
  display: flex;
  align-items: center;
  gap: 12px;

  justify-content: space-between;
  flex-wrap: wrap;
`;

export type Reports = { arch: Resource<Architecture>; problems: Resource<Problem[]> };

export function PartialChecks({ skipped }: { skipped: string[] }) {
  if (!skipped.length) return null;
  const reason = `Automatic checks skipped these rules: ${skipped.join(', ')}`;
  return <small title={reason}> (partial)</small>;
}

type Setup = NonNullable<Architecture['setup']>;

const SetupCard = styled.div`
  display: grid;
  gap: 14px;
  max-width: 620px;
  line-height: 1.55;
  pre.source {
    background: var(--plane);
  }
`;

const Choices = styled.div`
  display: flex;
  gap: 10px;
  flex-wrap: wrap;
`;

type SetupProps = { setup: Setup; refresh: () => void; refreshing?: boolean; error?: string };

export function SetupPanel(props: SetupProps) {
  return (
    <section className="sheet">
      <h2>Set up architecture checks</h2>
      <SetupCard className="card">
        <SetupAction {...props} />
      </SetupCard>
    </section>
  );
}

function SetupAction({ setup, refresh, refreshing, error }: SetupProps) {
  switch (setup.action) {
    case 'start':
      return (
        <>
          <p>
            Choose a workflow to define your layers and rules. Review the proposed specification
            before applying it.
          </p>
          <Choices>
            <Button variant="contained" href="#/workflows/start_existing">
              Existing project
            </Button>
            <Button variant="outlined" href="#/workflows/start_new">
              New project
            </Button>
          </Choices>
        </>
      );
    case 'resume':
      return (
        <>
          <p>Continue the saved workflow to finish setting up your architecture rules.</p>
          <Choices>
            <Button variant="contained" href={runLink(setup.run)}>
              Resume setup #{setup.run}
            </Button>
          </Choices>
        </>
      );
    case 'terminal':
      return (
        <>
          <p>
            {setup.overwrite
              ? 'A setup workflow is missing. Seeding restores it and overwrites bundled skills and tasks.'
              : 'Run these commands from the project root to install the default workflows, skills, tasks and document templates.'}
          </p>
          <pre className="source">{setup.commands.join('\n')}</pre>
          <Choices>
            <Button variant="outlined" onClick={refresh} disabled={refreshing}>
              Refresh setup
            </Button>
            {refreshing && <Loading label="Refreshing setup…" inline />}
            {error && <span role="alert">{error}</span>}
          </Choices>
        </>
      );
  }
}
