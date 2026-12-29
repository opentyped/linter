import type { File, Tie } from '@/api';

import { List } from './list';
import { Swatch } from './swatch';

type Props = { file: File; onSelect: (path: string) => void };

export function About({ file, onSelect }: Props) {
  const possible = [...file.uses, ...file.usedBy].some((tie) => !tie.sure);
  return (
    <section>
      {possible && (
        <p>
          Package references identify a module or package. Only confirmed file references draw lines
          on the map.
        </p>
      )}
      <Ties title="Uses" hue="--ink" ties={file.uses} onSelect={onSelect} />
      <Ties title="Used by" hue="--focus" ties={file.usedBy} onSelect={onSelect} />
    </section>
  );
}

type TiesProps = Pick<Props, 'onSelect'> & { title: string; hue: string; ties: Tie[] };

function Ties({ title, hue, ties, onSelect }: TiesProps) {
  const sorted = [...Map.groupBy(ties, (tie) => tie.file)].map(([file, entries]) => {
    const confirmed = entries.find((tie) => tie.sure)?.count ?? 0;
    const indirect = entries.find((tie) => !tie.sure)?.count ?? 0;
    return { file, confirmed, indirect };
  });
  sorted.sort((a, b) => b.confirmed - a.confirmed || b.indirect - a.indirect);
  return (
    <>
      <h3>
        <Swatch hue={hue} />
        {title} <span>{sorted.length}</span>
      </h3>
      <List items={sorted} size={53}>
        {({ file, confirmed, indirect }) => (
          <button
            onClick={() => {
              onSelect(file.path);
            }}
          >
            <strong>{file.path}</strong>
            <p>
              {!!confirmed && references(confirmed)}
              {!!indirect && (
                <>
                  {confirmed ? ' · ' : ''}
                  {references(indirect, 'package ')}
                </>
              )}
            </p>
          </button>
        )}
      </List>
    </>
  );
}

export function references(count: number, kind = '') {
  return `${count.toLocaleString()} ${kind}${count === 1 ? 'reference' : 'references'}`;
}

type FilesProps = { files: File[]; folder?: string; onSelect: Props['onSelect'] };

export function Files({ files, folder, onSelect }: FilesProps) {
  return (
    <List items={files} size={34}>
      {({ path }) => (
        <button
          title={folder === undefined ? undefined : path}
          aria-label={path}
          onClick={() => {
            onSelect(path);
          }}
        >
          {folder === undefined ? path : <SourcePath path={path.slice(folder.length)} />}
        </button>
      )}
    </List>
  );
}

function SourcePath({ path }: { path: string }) {
  const split = path.lastIndexOf('/') + 1;
  return (
    <span className="source-path">
      <span>{path.slice(0, split)}</span>
      <span>{path.slice(split)}</span>
    </span>
  );
}
