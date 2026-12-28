import styled from '@emotion/styled';
import Alert from '@mui/material/Alert';
import Button from '@mui/material/Button';
import TextField from '@mui/material/TextField';
import { useState } from 'react';

import { FindingMessage, useRecheck } from '@/_components/finding';
import { progress } from '@/_components/loading';
import { Lineup, type Reports } from '@/_components/report';
import { Status, unavailable } from '@/_components/status';
import type { Problem } from '@/api';
import { canPreview, specPath } from '@/api/findings';
import { documentLink, layerLink, ruleSourceLink } from '@/api/routes';

const pageSize = 100;
type Props = Reports & { skipped: string[]; retry: () => void };

type Review = { id: string; paths: string[] };

function groupReviews(problems: Problem[]) {
  const entries: (Problem | Review)[] = [];
  const reviews = new Map<string, Review>();
  for (const problem of problems) {
    const id = problem.document;
    if (problem.rule !== 'docs' || !id || problem.line !== null) {
      entries.push(problem);
      continue;
    }
    let review = reviews.get(id);
    if (!review) {
      review = { id, paths: [] };
      reviews.set(id, review);
      entries.push(review);
    }
    review.paths.push(problem.path);
  }
  return entries;
}

export function Findings({ arch, problems, skipped, retry }: Props) {
  const { page, recheck } = useRecheck(retry);
  const [query, setQuery] = useState('');
  const [limit, setLimit] = useState(pageSize);

  const term = query.trim().toLowerCase();
  const rows = term
    ? problems.data?.filter(({ path, message, rule, hint, document }) =>
        [path, message, rule, hint, document].join(' ').toLowerCase().includes(term),
      )
    : problems.data;
  const entries = rows && groupReviews(rows);

  return (
    <div ref={page} className="sheet">
      <h2>Issues</h2>
      {skipped.length > 0 && (
        <Alert severity="info">
          Automatic checks skip rules that run programs. Skipped rules include {skipped.join(', ')}.
        </Alert>
      )}
      <TextField
        label="Search rule, path, message, hint or document"
        type="search"
        value={query}
        onChange={(event) => {
          setQuery(event.target.value);
          setLimit(pageSize);
        }}
      />
      {!rows || !entries ? (
        <Status
          retry={problems.error !== undefined || arch.error !== undefined ? retry : undefined}
          label={progress.issues}
          error={problems.error ?? unavailable(arch)}
        />
      ) : (
        <div className="card">
          <h3>
            {rows.length.toLocaleString()} {rows.length === 1 ? 'issue' : 'issues'}
          </h3>
          {entries
            .slice(0, limit)
            .map((entry) =>
              'paths' in entry ? (
                <ReviewRow key={entry.id} review={entry} />
              ) : (
                <IssueRow key={JSON.stringify(entry)} problem={entry} recheck={recheck} />
              ),
            )}
          {entries.length > limit && (
            <Button
              onClick={() => {
                setLimit((current) => current + pageSize);
              }}
            >
              Show more
            </Button>
          )}
        </div>
      )}
    </div>
  );
}

function ReviewRow({ review: { id, paths } }: { review: Review }) {
  return (
    <Issue className="row">
      <Lineup>
        <span>
          Review document{' '}
          <a href={documentLink(id)} aria-label={'Review ' + id}>
            {id}
          </a>
        </span>
      </Lineup>
      <details>
        <summary>
          {paths.length} tracked {paths.length === 1 ? 'file' : 'files'} changed or disappeared
          since the last review
        </summary>
        <ul>
          {paths.map((path) => (
            <li key={path}>
              <a href={layerLink(path)}>{path}</a>
            </li>
          ))}
        </ul>
      </details>
    </Issue>
  );
}

function IssueRow({ problem, recheck }: { problem: Problem; recheck: () => void }) {
  const { path, line, hint, spec, rule } = problem;
  const inSpec = path === specPath;
  const href = inSpec ? ruleSourceLink(line ?? spec) : layerLink(path);
  const preview = canPreview(problem);
  return (
    <Issue className="row">
      <Lineup>
        <span>
          <code>{rule}</code>
          {spec > 0 && (
            <small>
              {' '}
              · <a href={ruleSourceLink(spec)}>stopslop.spec · {spec}</a>
            </small>
          )}
        </span>
        {preview && <a href={href}>{inSpec ? 'Show in Rules' : 'Show in Layers'}</a>}
      </Lineup>
      {!preview && (
        <a href={href}>
          {path}
          {line !== null && line > 0 && `:${line}`}
        </a>
      )}
      <p>
        <FindingMessage problem={problem} showLocation recheck={recheck} />
      </p>
      {hint && <small>{hint}</small>}
    </Issue>
  );
}

// The whole row opens source. File and document links keep their own actions.
const Issue = styled.article`
  position: relative;
  summary {
    color: var(--soft);
    cursor: pointer;
    font-size: 13px;
    padding-block: 4px;
  }
  ul {
    padding-inline-start: 18px;
    margin-block: 6px;
    line-height: 1.7;
    overflow-wrap: anywhere;
  }
  a {
    position: relative;
    z-index: 1;
  }
  button[aria-haspopup='dialog']::after {
    content: '';
    position: absolute;
    inset: 0;
    border-radius: 4px;
  }
  button:focus-visible::after {
    outline: 2px solid var(--accent);
  }
`;
