import styled from '@emotion/styled';
import Arrow from '@mui/icons-material/ArrowForward';
import Alert from '@mui/material/Alert';
import Button from '@mui/material/Button';

import { Loading, type LoadingLabel, progress } from '@/_components/loading';
import { Lineup, PartialChecks, type Reports } from '@/_components/report';
import { unavailable } from '@/_components/status';
import type { Problem, Repo } from '@/api';
import type { Tool } from '@/api/http';
import type { Resource } from '@/store/app';
import { hues } from '@/theme';

const Metrics = styled.div`
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 14px;
  align-items: start;
  a {
    font-weight: 500;
    color: var(--soft);
    text-decoration: none;
  }
  a:hover {
    border-color: var(--accent);
    text-decoration: none;
  }
  svg {
    float: right;
    color: var(--accent);
  }
  b {
    display: block;
    font-size: 26px;
    font-weight: 650;
    margin-top: 10px;
    color: var(--ink);
    font-variant-numeric: tabular-nums;
  }

  @media (max-width: 1000px) {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
  @media (max-width: 760px) {
    svg {
      display: none;
    }
  }
`;

const Meter = styled.div`
  display: grid;
  grid-template-columns: 32% 1fr 44px;
  align-items: center;
  gap: 10px;
  text-align: right;
  margin-top: 16px;
  font-variant-numeric: tabular-nums;
  span {
    text-align: left;
  }
  div,
  i {
    display: block;
    height: 7px;
    border-radius: 3px;
    background: var(--plane);
  }
`;

type Resources = Reports & { repo: Resource<Repo>; tools: Resource<Tool[]> };

// The map and checks only run after a locked specification is available.
function pending({ arch, repo, problems, tools }: Resources): LoadingLabel | undefined {
  if (!arch.data && !arch.error) return 'Loading project…';
  if (arch.data && !unavailable(arch)) {
    if (!repo.data && !repo.error) return progress.files;
    if (!problems.data && !problems.error) return progress.issues;
  }
  if (!tools.data && !tools.error) return progress.tools;
}

export function Overview({
  arch,
  repo,
  problems,
  tools,
  skipped,
  retry,
}: Resources & { skipped: string[]; retry: () => void }) {
  const files = repo.data?.files.filter((f) => !f.test);
  const loading = pending({ arch, repo, problems, tools });

  const metrics = [
    ['Source files', files?.length, 'layers'],
    ['Issues', problems.data?.length, 'issues', skipped],
    ['MCP tools', tools.data?.length, 'tools'],
  ] as const;
  return (
    <div className="sheet">
      <Lineup className="lineup">
        <h2>Project overview</h2>
        {loading && <Loading label={loading} inline />}
        {[arch, repo, problems, tools].some((resource) => resource.error) && (
          <Button onClick={retry}>Retry</Button>
        )}
        <Button variant="outlined" href="#/rules">
          {arch.data?.spec ? (arch.data.locked ? 'Locked' : 'Unlocked') : 'View rules'}
        </Button>
      </Lineup>
      <Messages {...{ arch, repo, problems, tools }} />
      <Metrics className="metrics">
        {metrics.map(([name, total, path, omitted]) => (
          <a className="card" href={`#/${path}`} key={name}>
            <Arrow fontSize="small" />
            {name}
            {omitted && <PartialChecks skipped={omitted} />}
            <b>{total?.toLocaleString() ?? '—'}</b>
          </a>
        ))}
      </Metrics>
      {arch.data && !unavailable(arch) && <Charts {...{ repo, problems, skipped }} />}
    </div>
  );
}

function Messages({ arch, repo, problems, tools }: Resources) {
  const reason = unavailable(arch);
  const errors = new Set([repo.error, problems.error, tools.error]);
  return (
    <>
      {reason && <Alert severity={arch.error ? 'warning' : 'info'}>{reason}</Alert>}
      {[...errors].map(
        (message) =>
          message &&
          message !== reason && (
            <Alert severity="warning" key={message}>
              {message}
            </Alert>
          ),
      )}
    </>
  );
}

function Charts({
  repo,
  skipped,
  problems,
}: {
  repo: Resource<Repo>;
  skipped: string[];
  problems: Resource<Problem[]>;
}) {
  const files = repo.data?.files.filter((f) => !f.test);
  const groups = Map.groupBy(files ?? [], (f) => f.layer);
  const colors = repo.data && hues(repo.data);
  const counts = Map.groupBy(problems.data ?? [], (p) => p.rule);
  return (
    <div className="columns">
      <div className="card">
        <Lineup className="lineup">
          <h3>Files by layer</h3>
          <Button href="#/layers">Open map</Button>
        </Lineup>
        {files?.length === 0 && <p>No source files to display.</p>}
        {[...groups]
          .sort((a, b) => b[1].length - a[1].length)
          .map(([layer, items]) => (
            <Meter key={layer} className="meter">
              <span>{layer}</span>
              <div>
                <i
                  style={{
                    width: `${(100 * items.length) / (files?.length ?? 1)}%`,
                    background: `var(${colors?.get(layer) ?? '--edge'})`,
                  }}
                />
              </div>
              {items.length}
            </Meter>
          ))}
      </div>
      <div className="card">
        <Lineup className="lineup">
          <h3>
            Issues by rule
            <PartialChecks skipped={skipped} />
          </h3>
          <Button href="#/issues">All issues</Button>
        </Lineup>
        {problems.data?.length === 0 && (
          <p>{skipped.length ? 'No issues found by completed checks.' : 'No issues.'}</p>
        )}
        {[...counts]
          .sort((a, b) => b[1].length - a[1].length)
          .slice(0, 10)
          .map(([name, items]) => (
            <Lineup key={name} className="lineup row">
              <code>{name}</code>
              <b>{items.length}</b>
            </Lineup>
          ))}
      </div>
    </div>
  );
}
