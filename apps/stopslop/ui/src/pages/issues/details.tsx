import Close from '@mui/icons-material/Close';
import Button from '@mui/material/Button';
import IconButton from '@mui/material/IconButton';

import { firmLabel, useFindingSource } from '@/_components/finding';
import { type Issue, issueSource, issueTitle, RuleLink } from '@/_components/report';
import type { Problem } from '@/api';
import { canPreview, type Located, specPath } from '@/api/findings';
import { documentLink, layerLink, ruleSourceLink } from '@/api/routes';

import { Inspector } from './styles';

type Props = {
  entry: Issue;
  spec: string;
  query: string;
  close: () => void;
  recheck: () => void;
};

function sourceLink(path: string, line: number) {
  if (path === specPath) return ruleSourceLink(line);
  return path === '.' ? '#/layers' : layerLink(path);
}

function Reference({ entry }: { entry: Issue }) {
  const { path, line, spec, document } = entry.problem;
  if (document && line === null) {
    return (
      <Button
        variant="outlined"
        href={documentLink(document)}
        aria-label={'Open document ' + document}
      >
        Open document
      </Button>
    );
  }
  return <a href={sourceLink(path, line ?? spec)}>{issueSource(entry)}</a>;
}

function Rule({ problem, spec }: { problem: Problem; spec: string }) {
  const { spec: line } = problem;
  // The checked spec itself is previewed only after verifying its revision.
  const setting =
    line && spec && problem.path !== specPath
      ? spec.split(/\r?\n/, line)[line - 1]?.trim()
      : undefined;
  return (
    <section>
      <div className="references">
        <h4>Rule</h4>
        <RuleLink problem={problem} />
        {line > 0 && <a href={ruleSourceLink(line)}>stopslop.spec:{line}</a>}
      </div>
      {setting && <code className="setting">{setting}</code>}
    </section>
  );
}

function Files({ entry, query }: Pick<Props, 'entry' | 'query'>) {
  return (
    <section>
      <h4>{issueSource(entry)}</h4>
      <ul>
        {entry.paths?.map((path) => (
          <li key={path}>
            <a href={sourceLink(path, 0)}>
              {query && path.toLowerCase().includes(query) ? <mark>{path}</mark> : path}
            </a>
          </li>
        ))}
      </ul>
    </section>
  );
}

function Code({ problem, recheck }: { problem: Located; recheck: () => void }) {
  const { annotate, excerpt } = useFindingSource(problem, recheck);
  return (
    <section>
      <div className="references">
        <h4>Source</h4>
        {annotate}
      </div>
      {excerpt}
    </section>
  );
}

export function Details({ entry, spec, query, close, recheck }: Props) {
  const { problem, paths } = entry;
  const title = issueTitle(entry);
  const examples = !paths && problem.message !== title && problem.message.slice(title.length + 2);
  return (
    <Inspector tabIndex={-1} aria-labelledby="selected-issue">
      <header>
        <h3 id="selected-issue">{title}</h3>
        <IconButton size="small" aria-label="Close issue" onClick={close}>
          <Close fontSize="small" />
        </IconButton>
      </header>
      <div className="references">
        <Reference entry={entry} />
        {problem.firm && <span>{firmLabel}</span>}
      </div>
      {examples && <p className="examples">{examples}</p>}
      {problem.hint && (
        <section>
          <h4>How to fix</h4>
          <p>{problem.hint}</p>
        </section>
      )}
      {paths && <Files entry={entry} query={query} />}
      {!paths && <Rule problem={problem} spec={spec} />}
      {canPreview(problem) && <Code problem={problem} recheck={recheck} />}
    </Inspector>
  );
}
