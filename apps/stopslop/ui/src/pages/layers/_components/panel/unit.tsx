import { useMemo } from 'react';

import type { Direction } from '../map/connections';
import { direction, flow, pathPrefix, type Unit } from '../map/units';
import { Group } from './box';
import { Files } from './file';
import { type Actions, LayerLink } from './head';
import { List } from './list';

type Props = { unit: Unit; onSelect: Actions['onSelect'] };

export function UnitDetails({ unit, onSelect }: Props) {
  const folder = useMemo(() => pathPrefix(unit.files.map((file) => file.path)), [unit]);
  return (
    <>
      <section>
        <div className="meta">
          {unit.level === 'unknown' ? unit.layer : <LayerLink layer={unit.layer} />}
          <span>Rank {unit.rank}</span>
        </div>
        {unit.description && <div className="purpose">{unit.description}</div>}
        {!unit.uses.length && !unit.usedBy.length && <p>No direct connections.</p>}
      </section>
      <Related {...{ unit, onSelect }} side="usedBy" />
      <Related {...{ unit, onSelect }} side="uses" />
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
function evidence(unit: Unit, side: Direction) {
  const ties = unit.files.flatMap((local) => local[side].map((tie) => ({ ...tie, local })));
  const byFile = Map.groupBy(ties, (tie) => tie.file);
  return unit[side].map((other) => {
    const pairs = other.files.flatMap((file) => byFile.get(file) ?? []);
    pairs.sort((a, b) => Number(b.sure) - Number(a.sure) || b.count - a.count);
    const warning = side === 'uses' ? flow(unit, other) : flow(other, unit);
    const count = pairs.reduce((sum, pair) => sum + pair.count, 0);
    return { target: other, references: pairs, count, warning };
  });
}

function Related({ unit, side, onSelect }: Props & { side: Direction }) {
  const items = useMemo(() => evidence(unit, side), [unit, side]);
  if (!items.length) return null;
  return (
    <section>
      <h3>
        {direction[side]} <span>{items.length}</span>
      </h3>
      <List items={items} size={66}>
        {(link) => <Group {...link} {...{ side, onSelect }} />}
      </List>
    </section>
  );
}
