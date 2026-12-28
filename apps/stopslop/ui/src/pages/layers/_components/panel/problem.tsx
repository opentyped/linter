import { FindingMessage } from '@/_components/finding';
import { Loading, progress } from '@/_components/loading';
import { PartialChecks } from '@/_components/report';
import type { File, Problem } from '@/api';

import { List } from './list';

type Props = {
  skipped: string[];
  /** `null` while the rules run. */
  problems: Problem[] | null;
  /** Those of what is looked at; `null` for all. */
  files: File[] | null;
  onSelect: (path: string) => void;
  recheck: () => void;
};

/** Show all problems or limit them to the selected files. */
export function Problems({ problems, skipped, files, onSelect, recheck }: Props) {
  if (!problems) {
    return (
      <section>
        <Loading label={progress.issues} inline />
      </section>
    );
  }
  const here = files && new Set(files.map((file) => file.path));
  const shown = problems.filter((problem) => !here || here.has(problem.path));
  const title = shown.length === 1 ? 'problem' : 'problems';
  return (
    <section className="fill">
      <h2>
        {shown.length || skipped.length
          ? `${shown.length.toLocaleString()} ${title}${here ? ' here' : ''}`
          : 'Nothing is wrong'}
        <PartialChecks skipped={skipped} />
      </h2>
      <List items={shown} size={84}>
        {(p) => (
          <div className="problem">
            <button
              onClick={() => {
                onSelect(p.path);
              }}
            >
              {p.line === null ? p.path : `${p.path}:${p.line}`}
            </button>
            <div>
              <FindingMessage problem={p} recheck={recheck} />
            </div>
            <p>{p.hint === null ? p.rule : `${p.rule}: ${p.hint}`}</p>
          </div>
        )}
      </List>
    </section>
  );
}
