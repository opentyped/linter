import { useMemo, useState } from 'react';

import { SpecLine } from '@/_components/report';
import type { File, Repo } from '@/api';

import type { Direction, Reference } from '../map/connections';
import { direction, flow, pathPrefix, type Unit } from '../map/units';
import { endpoints, Group, Pair } from './box';
import { Files, references } from './file';
import { type Actions, LayerLink } from './head';
import { List } from './list';

type Props = { repo: Repo; unit: Unit; hidden: ReadonlySet<string>; onSelect: Actions['onSelect'] };

export function UnitDetails(props: Props) {
  const { unit, onSelect } = props;
  const folder = useMemo(() => pathPrefix(unit.files.map((file) => file.path)), [unit]);
  return (
    <>
      <section>
        <div className="meta">
          {unit.level === 'unknown' ? unit.layer : <LayerLink layer={unit.layer} />}
          <span title="Ranks compare siblings in this view. Higher ranks should depend on lower ones.">
            Rank {unit.rank}
          </span>
        </div>
        {unit.description && <div className="purpose">{unit.description}</div>}
        {!unit.uses.length && !unit.usedBy.length && <p>No direct connections among siblings.</p>}
      </section>
      <Related {...props} side="usedBy" />
      <Related {...props} side="uses" />
      <section>
        <h3>
          Source files <span>{unit.files.length}</span>
        </h3>
        {!!unit.files.length && <p>Open a file in the Packages map.</p>}
        {folder && <p>{folder}</p>}
        <Files files={unit.files} folder={folder} onSelect={onSelect} />
      </section>
    </>
  );
}

// File ties explain an existing unit dependency. They never add a neighbor.
function evidence(repo: Repo, unit: Unit, side: Direction) {
  const members = new Set(unit.files);
  const calls = repo.connections.flatMap(({ from, to, via, line }) => {
    const caller = repo.files[from];
    const receiver = repo.files[to];
    if (!caller || !receiver || !members.has(side === 'uses' ? caller : receiver)) return [];
    return [{ from: caller, to: receiver, via, line }];
  });
  const declared = Map.groupBy(calls, (call) => (side === 'uses' ? call.to : call.from));
  const ties = unit.files.flatMap((local) => local[side].map((tie) => ({ ...tie, local })));
  const byFile = Map.groupBy(ties, (tie) => tie.file);
  const siblings = unit[side].map((other) => {
    const pairs = other.files.flatMap((file) => byFile.get(file) ?? []);
    pairs.sort((a, b) => Number(b.sure) - Number(a.sure) || b.count - a.count);
    const warning = side === 'uses' ? flow(unit, other) : flow(other, unit);
    const count = pairs.reduce((sum, pair) => sum + pair.count, 0);
    const declarations = other.files.flatMap((file) => declared.get(file) ?? []);
    return { target: other, references: pairs, count, warning, declarations };
  });
  const outside = unit.outside.flatMap(({ key, label, files }) => {
    const indexed = files.flatMap((file) => byFile.get(file) ?? []).filter((tie) => tie.sure);
    const calls = files.flatMap((file) => declared.get(file) ?? []);
    if (!indexed.length && !calls.length) return [];
    return [{ key, label, indexed, calls }];
  });
  return { siblings, outside };
}

type Call = { from: File; to: File; via: string; line: number };
type Destination = { key: string; label: string; indexed: Reference[]; calls: Call[] };

type Select = Pick<Props, 'onSelect'>;

function Declaration({ call, onSelect }: Select & { call: Call }) {
  const { from, to, via, line } = call;
  return (
    <Pair {...{ from, to, onSelect }}>
      {via.toUpperCase()} · declared · <SpecLine line={line} /> →
    </Pair>
  );
}

function Outside({ group, side, onSelect }: Select & { group: Destination; side: Direction }) {
  const [limit, setLimit] = useState(0);
  const { label, indexed, calls } = group;
  const count = indexed.reduce((sum, tie) => sum + tie.count, 0);
  return (
    <details
      onToggle={(event) => {
        setLimit(event.currentTarget.open ? 20 : 0);
      }}
    >
      <summary>
        <strong>{label}</strong>
        {!!count && <> · {references(count, 'indexed ')}</>}
        {!!calls.length && <> · {calls.length} declared</>}
      </summary>
      {calls.slice(0, limit).map((call) => (
        <Declaration key={call.line} {...{ call, onSelect }} />
      ))}
      {indexed.slice(0, Math.max(0, limit - calls.length)).map((tie) => {
        const [from, to] = endpoints(tie, side);
        return (
          <Pair key={JSON.stringify([from.path, to.path])} {...{ from, to, onSelect }}>
            {references(tie.count, 'indexed ')} →
          </Pair>
        );
      })}
      {limit > 0 && limit < calls.length + indexed.length && (
        <button
          onClick={() => {
            setLimit(limit + 20);
          }}
        >
          Show more evidence
        </button>
      )}
    </details>
  );
}

function Related({ repo, unit, side, onSelect, hidden }: Props & { side: Direction }) {
  const { siblings, outside } = useMemo(() => evidence(repo, unit, side), [repo, unit, side]);
  return (
    <>
      {!!siblings.length && (
        <section>
          <h3>
            {direction[side]}
            {outside.length > 0 && ' within this scope'} <span>{siblings.length}</span>
          </h3>
          <List items={siblings} size={66}>
            {({ declarations, ...link }) => (
              <Group {...link} {...{ side, onSelect }}>
                {hidden.has(link.target.layer) && <p>Hidden on the map</p>}
                {declarations.map((call) => (
                  <Declaration key={call.line} {...{ call, onSelect }} />
                ))}
              </Group>
            )}
          </List>
        </section>
      )}
      {!!outside.length && (
        <section>
          <h3>
            {side === 'uses' ? 'Uses' : 'Used by'} outside this scope <span>{outside.length}</span>
          </h3>
          <List items={outside} size={40}>
            {(group) => <Outside key={group.key} {...{ group, side, onSelect }} />}
          </List>
        </section>
      )}
    </>
  );
}
