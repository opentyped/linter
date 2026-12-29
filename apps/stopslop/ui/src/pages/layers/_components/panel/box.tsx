import { type ReactNode, useMemo, useState } from 'react';

import type { File } from '@/api';

import { type Connection, connections, type Direction, type Reference } from '../map/connections';
import type { Box, Tree } from '../map/tree';
import type { Unit } from '../map/units';
import { Files, references } from './file';
import type { Actions } from './head';
import { List } from './list';
import { Swatch } from './swatch';

type Props = {
  box: Box;
  tree: Tree;
  onSelect: Actions['onSelect'];
};

export function Inside({ box, tree, onSelect }: Props) {
  const files = useMemo(() => box.files.toSorted((a, b) => b.lines - a.lines), [box]);
  return (
    <section>
      <Neighbors {...{ box, tree, onSelect }} side="uses" />
      <Neighbors {...{ box, tree, onSelect }} side="usedBy" />
      {!!box.boxes.length && (
        <>
          <h3>
            Groups inside <span>{box.boxes.length}</span>
          </h3>
          <List items={box.boxes} size={34}>
            {(group) => (
              <button
                onClick={() => {
                  onSelect(group.key);
                }}
              >
                {group.name} <span className="count">{group.files.length}</span>
              </button>
            )}
          </List>
        </>
      )}
      <h3>
        Files <span>{files.length}</span>
      </h3>
      <Files files={files} onSelect={onSelect} />
    </section>
  );
}

type Links = Pick<Props, 'onSelect'> & { side: Direction };

function Neighbors({ box, tree, side, onSelect }: Props & Links) {
  const groups = useMemo(() => connections(tree, box, side), [box, tree, side]);
  const out = side === 'uses';
  return (
    <>
      <h3>
        <Swatch hue={out ? '--ink' : '--focus'} />
        {out ? 'Uses' : 'Used by'} <span>{groups.length}</span>
      </h3>
      <List items={groups} size={80}>
        {(group) => <Group {...group} {...{ side, onSelect }} />}
      </List>
    </>
  );
}

type GroupProps = Links &
  Omit<Connection, 'target'> & {
    target: Connection['target'] | Unit;
    warning?: string;
    children?: ReactNode;
  };

export function Group({
  target,
  count,
  references: ties,
  warning,
  side,
  onSelect,
  children,
}: GroupProps) {
  const key = 'path' in target ? target.path : target.key;
  const unit = 'rank' in target;
  const name = 'path' in target ? target.path : unit ? target.label : target.name;
  return (
    <div className="connection">
      <button
        title={unit ? target.layer : undefined}
        onClick={() => {
          onSelect(key, unit ? 'levels' : undefined);
        }}
      >
        <strong>{name}</strong>
        {warning && (
          <b className="warning" data-flow={warning}>
            {' '}
            · {warning}
          </b>
        )}
        {!!count && <> · {references(count)}</>}
      </button>
      {children}
      <Evidence {...{ ties, side, onSelect }} />
    </div>
  );
}

function Evidence({ ties, side, onSelect }: Links & { ties: Reference[] }) {
  const [first] = ties;
  const [limit, setLimit] = useState(0);
  const basename = (file: File) => file.path.split('/').at(-1);
  if (!first) return null;
  const [from, to] = endpoints(first, side);
  return (
    <details
      onToggle={(event) => {
        setLimit(event.currentTarget.open ? 20 : 0);
      }}
    >
      <summary>
        {`${basename(from) ?? ''} → ${basename(to) ?? ''}${first.sure ? '' : ' (package)'}`}
        {ties.length > 1 && ` +${ties.length - 1}`}
      </summary>
      {ties.slice(0, limit).map((tie, i) => {
        const [from, to] = endpoints(tie, side);
        return (
          <Pair key={i} {...{ from, to, onSelect }}>
            {references(tie.count, tie.sure ? '' : 'package ')} to
          </Pair>
        );
      })}
      {limit > 0 && limit < ties.length && (
        <button
          onClick={() => {
            setLimit(limit + 20);
          }}
        >
          Show more references
        </button>
      )}
    </details>
  );
}

export function endpoints(tie: Reference, side: Direction) {
  return side === 'uses' ? ([tie.local, tie.file] as const) : ([tie.file, tie.local] as const);
}

type PairProps = Pick<Props, 'onSelect'> & { from: File; to: File; children: ReactNode };

export function Pair({ from, to, onSelect, children }: PairProps) {
  return (
    <div className="pair">
      <button
        onClick={() => {
          onSelect(from.path);
        }}
      >
        {from.path}
      </button>
      <p>{children}</p>
      <button
        onClick={() => {
          onSelect(to.path);
        }}
      >
        {to.path}
      </button>
    </div>
  );
}
