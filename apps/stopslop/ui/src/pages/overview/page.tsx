import ArrowForward from '@mui/icons-material/ArrowForward';
import Button from '@mui/material/Button';
import useMediaQuery from '@mui/material/useMediaQuery';
import { useMemo } from 'react';

import { progress } from '@/_components/loading';
import { issueEntries, IssueList, type Reports } from '@/_components/report';
import { Status, unavailable } from '@/_components/status';

import { Activity } from './activity';
import { Board, Header, Panel, Summary } from './styles';

type Props = Reports & { skipped: string[]; retry: () => void };

export function Overview({ arch, problems, skipped, retry }: Props) {
  const stacked = useMediaQuery('(max-width: 1080px)');
  const issues = useMemo(() => problems.data && issueEntries(problems.data), [problems.data]);
  const error = problems.error ?? unavailable(arch);
  return (
    <Board aria-label="Project overview">
      <Panel aria-labelledby="latest-issues">
        <Header>
          <h2 id="latest-issues">
            Issues {issues && <span>{issues.length.toLocaleString()}</span>}
          </h2>
          <Button href="#/issues" endIcon={<ArrowForward />}>
            All issues
          </Button>
        </Header>
        {skipped.length > 0 && (
          <Summary>
            <summary>{skipped.length} checks skipped</summary>
            These rules run external programs. Run <code>stopslop check</code> to include{' '}
            {skipped.join(', ')}.
          </Summary>
        )}
        {issues ? (
          issues.length ? (
            <IssueList entries={issues.slice(0, stacked ? 4 : 15)} />
          ) : (
            <p>No issues found{skipped.length ? ' in the completed checks' : ''}.</p>
          )
        ) : (
          <Status error={error} label={progress.issues} retry={retry} />
        )}
      </Panel>
      <Activity />
    </Board>
  );
}
