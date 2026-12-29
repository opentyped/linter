import styled from '@emotion/styled';
import ChevronRight from '@mui/icons-material/ChevronRight';
import Button from '@mui/material/Button';
import type { KeyboardEvent } from 'react';

import type { Problem } from '@/api';
import type { Resource } from '@/store/app';

import { documentLink, ruleSourceLink, runLink } from '../api/routes';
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

export type Issue = { id: string; problem: Problem; paths?: string[] };

// Template violations point at the project database, even when the same
// document also has changed source files. They need a separate fix.
function reviewDocument({ rule, line, document, path }: Problem) {
  if (rule === 'docs' && line === null && path !== 'stopslop/stopslop.db') return document;
}

// Keep links independent of report order and file revisions. Several checks
// can report different messages at the very same source and spec lines.
function findingId({ path, rule, line, spec, message }: Problem) {
  let signature = 0;
  for (let i = 0; i < message.length; i++) {
    signature = Math.imul(signature, 31) + message.charCodeAt(i);
  }
  return `finding/${rule}/${spec}/${line ?? 0}/${(signature >>> 0).toString(36)}/${path}`;
}

export function issueEntries(problems: readonly Problem[]): Issue[] {
  const entries: Issue[] = [];
  const reviews = new Map<string, string[]>();
  const occurrences = new Map<string, number>();
  for (const problem of problems) {
    const document = reviewDocument(problem);
    if (document) {
      const paths = reviews.get(document);
      if (paths) paths.push(problem.path);
      else {
        const files = [problem.path];
        reviews.set(document, files);
        entries.push({ id: 'review/' + document, problem, paths: files });
      }
    } else {
      const key = findingId(problem);
      const count = occurrences.get(key) ?? 0;
      occurrences.set(key, count + 1);
      entries.push({ id: count ? `${count}/${key}` : key, problem });
    }
  }
  return entries;
}

export function issueLink({ id }: Issue) {
  return '#/issues/' + encodeURIComponent(id);
}

export function issueTitle({ problem, paths }: Issue) {
  const { message, rule, document } = problem;
  if (paths && document) return 'Review ' + document;
  if (rule === 'untracked') {
    const summary = /^\d+ files are not tracked, more than \d+(?=: )/.exec(message);
    if (summary) return summary[0];
  }
  return message;
}

export function issueSource({ problem, paths }: Issue) {
  if (paths)
    return paths.length === 1
      ? '1 file changed or deleted'
      : `${paths.length} files changed or deleted`;
  const { document, line, path } = problem;
  if (document && line === null) return document;
  if (path === '.') return 'Project root';
  return line ? [path, line].join(':') : path;
}

function move(event: KeyboardEvent<HTMLAnchorElement>) {
  if ([event.altKey, event.ctrlKey, event.metaKey, event.shiftKey].includes(true)) return;
  const link = event.currentTarget;
  const row = link.parentElement;
  const { key } = event;
  if (key === ' ') {
    event.preventDefault();
    link.click();
  }
  if (key !== 'ArrowUp' && key !== 'ArrowDown') return;
  event.preventDefault();
  const next = key === 'ArrowUp' ? row?.previousElementSibling : row?.nextElementSibling;
  next?.querySelector('a')?.focus();
}

function reveal(link: HTMLAnchorElement | null) {
  link?.scrollIntoView({ block: 'nearest' });
}

export function SpecLine({ line }: { line: number }) {
  return <a href={ruleSourceLink(line)}>stopslop.spec:{line}</a>;
}

export function RuleLink({ problem }: { problem: Problem }) {
  const { rule, spec } = problem;
  if (!spec || rule === 'spec') return <code>{rule}</code>;
  return (
    <a href={'#/rules/definitions/' + encodeURIComponent(rule)} aria-label={'View rule ' + rule}>
      {rule}
    </a>
  );
}

function Related({ problem }: { problem: Problem }) {
  const { document, line, rule } = problem;
  if (rule === 'spec') return <a href={ruleSourceLink(line ?? problem.spec)}>{rule}</a>;
  if (document && line === null) {
    return (
      <a href={documentLink(document)} aria-label={`Open ${document} in Docs`}>
        {rule}
      </a>
    );
  }
  return <RuleLink problem={problem} />;
}

function Location({ source }: { source: string }) {
  const split = source.lastIndexOf('/') + 1;
  return (
    <span title={source}>
      {split > 0 && <span>{source.slice(0, split)}</span>}
      <span>{source.slice(split)}</span>
    </span>
  );
}

type ListProps = { entries: Issue[]; detail?: { selected?: string; firmLabel: string } };

export function IssueList({ entries, detail }: ListProps) {
  return (
    <Rows aria-label="Issues" role="list">
      {entries.map((entry) => {
        const { id, problem } = entry;
        const current = id === detail?.selected;
        const title = issueTitle(entry);
        return (
          <li key={id}>
            <a
              href={issueLink(entry)}
              aria-current={current || undefined}
              ref={current ? reveal : undefined}
              onKeyDown={move}
            >
              <strong title={title}>
                {title}
                {!entry.paths && problem.firm && detail && <em>{detail.firmLabel}</em>}
              </strong>
              <Location source={issueSource(entry)} />
            </a>
            {detail ? <Related problem={problem} /> : <code>{problem.rule}</code>}
            <ChevronRight fontSize="small" />
          </li>
        );
      })}
    </Rows>
  );
}

const Rows = styled.ul`
  container-type: inline-size;
  list-style: none;
  padding: 0;
  min-width: 0;
  li {
    position: relative;
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto 18px;
    align-items: center;
    column-gap: 10px;
    padding: 9px 16px;
    min-height: 44px;
    line-height: 1.4;
  }
  li + li {
    border-top: 1px solid var(--line);
  }
  li:hover {
    background: var(--plane);
  }
  li:has([aria-current]) {
    box-shadow: inset 3px 0 var(--accent);
    background: var(--selected);
  }
  li > a:first-child {
    display: grid;
    grid-area: 1 / 1 / 2 / 3;
    grid-template-columns: subgrid;
    row-gap: 3px;
    color: var(--ink);
    text-decoration: none;
    outline: none;
  }
  li > a:first-child::after {
    content: '';
    position: absolute;
    inset: 0;
  }
  li > a:first-child:focus-visible::after {
    outline: 2px solid var(--focus);
    outline-offset: -2px;
  }
  strong {
    grid-column: 1 / -1;
    display: -webkit-box;
    -webkit-line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
    overflow-wrap: anywhere;
    font-weight: 600;
    font-size: 13px;
  }
  em {
    display: inline-block;
    color: var(--soft);
    border-left: 2px solid var(--critical);
    font-weight: 500;
    font-size: 11px;
    font-style: normal;
    margin-left: 9px;
    padding-left: 6px;
  }
  a > span {
    display: flex;
    min-width: 0;
    color: var(--soft);
    font-size: 12px;
  }
  span > span,
  li > :nth-child(2) {
    white-space: nowrap;
    text-overflow: ellipsis;
    overflow: hidden;
  }
  span > span:last-child {
    flex-shrink: 0;
    max-width: 100%;
  }
  li > :nth-child(2) {
    grid-area: 1 / 2;
    align-self: end;
    justify-self: start;
    color: var(--soft);
    font: 12px/1.4 var(--mono);
    max-width: min(30cqi, 100%);
  }
  li > a:nth-child(2) {
    position: relative;
    padding-block: 4px;
    margin-block: -4px;
    color: var(--accent);
    text-decoration: none;
    &:hover {
      text-decoration: underline;
    }
    &:focus-visible {
      outline: 2px solid var(--focus);
      outline-offset: 1px;
    }
  }
  svg {
    grid-area: 1 / 3;
    color: var(--soft);
    font-size: 18px;
  }
  li:has(a:first-child:is(:hover, :focus-visible, [aria-current])) :is(strong, svg) {
    color: var(--accent);
  }
  @container (min-width: 820px) {
    li {
      grid-template-columns: minmax(0, 1fr) clamp(90px, 12%, 150px) 18px;
      column-gap: 18px;
    }
    li > a:first-child {
      grid-column: 1;
      grid-template-columns: minmax(0, 1.45fr) minmax(0, 1fr);
      align-items: center;
      column-gap: 18px;
    }
    strong {
      grid-column: 1;
    }
    li > :nth-child(2) {
      align-self: center;
    }
  }
`;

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
