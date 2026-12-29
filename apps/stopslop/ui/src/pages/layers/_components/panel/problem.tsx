import { FindingMessage } from '@/_components/finding';
import { Loading, progress } from '@/_components/loading';
import { type Issue as Entry, issueEntries, issueLink, PartialChecks } from '@/_components/report';
import type { File, Problem } from '@/api';
import { locationOf, specPath } from '@/api/findings';
import { ruleSourceLink } from '@/api/routes';

import { List } from './list';

type Props = {
  skipped: string[];
  problems: Problem[] | null;
  files: File[] | null;
  path?: string;
  onSelect: (path: string) => void;
  recheck: () => void;
};

export function Problems({ problems, skipped, files, path, onSelect, recheck }: Props) {
  if (!problems) {
    return (
      <section>
        <Loading label={progress.issues} inline />
      </section>
    );
  }
  const here = files && new Set(files.map((file) => file.path));
  const shown = issueEntries(
    problems.filter((item) => !here || item.path === path || here.has(item.path)),
  );
  const title = shown.length === 1 ? 'issue' : 'issues';
  return (
    <section className={here ? 'scoped' : 'fill'}>
      <div className="scope">
        <h2>
          {shown.length.toLocaleString()} {title}
          {here && ' here'}
          <PartialChecks skipped={skipped} />
        </h2>
        <a href="#/issues">All issues</a>
      </div>
      <List items={shown} size={115}>
        {(entry) => <Issue {...{ entry, onSelect, recheck }} />}
      </List>
    </section>
  );
}

function Issue({
  entry,
  onSelect,
  recheck,
}: Pick<Props, 'onSelect' | 'recheck'> & { entry: Entry }) {
  const { problem, paths } = entry;
  const { path, line, spec, rule, hint } = problem;
  const name = locationOf(problem);
  return (
    <div className="problem">
      {path === specPath ? (
        <a href={ruleSourceLink(line ?? spec)}>{name}</a>
      ) : (
        <button
          className="path"
          onClick={() => {
            onSelect(path);
          }}
        >
          {name}
        </button>
      )}
      {paths && paths.length > 1 && (
        <details>
          <summary>{paths.length - 1} more changed files</summary>
          {paths.slice(1).map((other) => (
            <button
              key={other}
              onClick={() => {
                onSelect(other);
              }}
            >
              {other}
            </button>
          ))}
        </details>
      )}
      <div>
        <FindingMessage problem={problem} recheck={recheck} />
      </div>
      <p>
        <a href={issueLink(entry)} title="Open in Issues">
          {rule}
        </a>
        {spec > 0 && (
          <>
            {' '}
            · <a href={ruleSourceLink(spec)}>stopslop.spec · {spec}</a>
          </>
        )}
      </p>
      {hint && <p>{hint}</p>}
    </div>
  );
}
