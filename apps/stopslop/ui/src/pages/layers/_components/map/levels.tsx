import Cycle from '@mui/icons-material/Loop';
import Upward from '@mui/icons-material/WarningAmberRounded';
import Button from '@mui/material/Button';
import type { KeyboardEvent, ReactNode, Ref } from 'react';
import { useLayoutEffect, useRef, useState } from 'react';

import { paint } from '@/theme';

import { Diagram } from './rows';
import { direction, flow, type Parent, type Unit, type View } from './units';

type Props = {
  visible: Unit[];
  parents: Parent[];
  unresolved: boolean;
  onOpen: (path: Parent[]) => void;
  colors: Map<string, string>;
  unit?: Unit;
  onSelect: (path: string, view: View) => void;
  children: ReactNode;
};

function neighbors(unit?: Unit) {
  const links = new Map<Unit, string>();
  if (unit) {
    for (const other of unit.usedBy) links.set(other, 'usedBy');
    for (const other of unit.uses) links.set(other, links.has(other) ? 'both' : 'uses');
    links.set(unit, 'current');
  }
  return links;
}

export function Levels({
  visible,
  unit,
  parents,
  unresolved,
  onOpen,
  colors,
  onSelect,
  children,
}: Props) {
  const diagram = usePlace(parents);
  const [preview, show] = useState<string>();
  const active = unit ?? visible.find((item) => item.key === preview);
  const links = neighbors(active);
  const shown = unit ? visible.filter((item) => links.has(item)) : visible;
  const selected = useRef<HTMLButtonElement>(null);
  useLayoutEffect(() => {
    // Restoring all rows can move the keyboard trigger below the viewport.
    const target = selected.current ?? document.activeElement?.closest('.units button');
    target?.scrollIntoView({ block: 'nearest' });
  }, [unit]);

  const pick = (item: Unit) => {
    show(undefined);
    onSelect(item === unit ? '' : item.key, 'levels');
  };
  const inactive = active ? 'other' : '';
  const reset =
    unit &&
    (() => {
      pick(unit);
    });
  return (
    <Diagram ref={diagram} aria-label="Dependency levels">
      {unresolved && (
        <div role="alert">This level is missing or ambiguous. Choose a unit to open.</div>
      )}
      {!!parents.length && <Breadcrumbs {...{ parents, onOpen }} />}
      {shown.length ? (
        <>
          <Guide {...{ active, shown, reset }} />
          <Ranks key={parents.length} shown={shown}>
            {(item) => (
              <div className="unit" key={item.key}>
                <Node
                  {...{ item, active, pick, show }}
                  hue={colors.get(item.layer)}
                  selected={unit}
                  ref={unit === item ? selected : undefined}
                  relation={links.get(item) ?? inactive}
                />
                {item.parts.length > 0 && (
                  <button
                    className="open"
                    type="button"
                    data-key={item.key}
                    aria-label={`Open ${item.label}`}
                    title={`Open ${item.label}`}
                    onClick={() => {
                      show(undefined);
                      onOpen([...parents, item]);
                    }}
                  >
                    Open
                  </button>
                )}
              </div>
            )}
          </Ranks>
        </>
      ) : (
        <div className="empty">{children}</div>
      )}
    </Diagram>
  );
}

function Breadcrumbs({ parents, onOpen }: Pick<Props, 'parents' | 'onOpen'>) {
  return (
    <nav aria-label="Levels breadcrumb">
      {['All levels', ...parents.map((item) => item.label)].map((name, depth) =>
        depth === parents.length ? (
          <span key={depth} aria-current="page" tabIndex={-1} title={name}>
            {name}
          </span>
        ) : (
          <button
            key={depth}
            type="button"
            aria-label={name}
            title={name}
            onClick={() => {
              onOpen(parents.slice(0, depth));
            }}
          >
            {name}
          </button>
        ),
      )}
    </nav>
  );
}

function usePlace(parents: Parent[]) {
  const diagram = useRef<HTMLElement>(null);
  const previous = useRef(parents);
  useLayoutEffect(() => {
    const before = previous.current;
    previous.current = parents;
    const root = diagram.current;
    if (!root) return;
    const current = root.querySelector<HTMLElement>('nav [aria-current="page"]');
    current?.scrollIntoView({ block: 'nearest', inline: 'end' });
    if (before.length === parents.length) return;
    const opener = before[parents.length];
    const buttons = root.querySelectorAll<HTMLButtonElement>('.open');
    const target = [...buttons].find((button) => button.dataset.key === opener?.key);
    (target ?? current)?.focus();
  }, [parents]);
  return diagram;
}

function Ranks({ shown, children }: { shown: Unit[]; children: (item: Unit) => ReactNode }) {
  const rows = Map.groupBy(shown, (item) => item.rank);
  let previous = '';
  return (
    <div className="ranks" onKeyDown={move}>
      <div className="ladder">
        {[...rows].map(([rank, items]) => {
          const level = [...new Set(items.map((item) => item.level))].join(' · ');
          const label = previous === level ? '' : level;
          previous = level;
          return (
            <section key={rank} aria-label={`${level}, rank ${rank}`}>
              {label && <h2>{label}</h2>}
              <span className="rank">{rank}</span>
              <div className="units">{items.map(children)}</div>
            </section>
          );
        })}
      </div>
    </div>
  );
}

function count(items: Unit[], shown: Set<Unit>) {
  const hidden = items.filter((item) => !shown.has(item)).length;
  return hidden ? `${items.length} (${hidden} hidden)` : items.length;
}

function Guide({ active, shown, reset }: { active?: Unit; shown: Unit[]; reset?: () => void }) {
  if (active) {
    const visible = new Set(shown);
    return (
      <header>
        <strong>{active.label}</strong>
        <span className="usedBy">
          {direction.usedBy} {count(active.usedBy, visible)}
        </span>
        <span className="uses">
          {direction.uses} {count(active.uses, visible)}
        </span>
        {reset && <Button onClick={reset}>All units</Button>}
      </header>
    );
  }
  const warnings = new Set(shown.flatMap((item) => item.uses.map((to) => flow(item, to))));
  return (
    <header>
      <span>↓ Expected dependency flow</span>
      <span className="hint">Select a unit to trace its connections</span>
      {warnings.has('Upward') && (
        <span className="upward">
          <Upward /> Upward
        </span>
      )}
      {warnings.has('Cycle') && (
        <span className="cycle">
          <Cycle /> Cycle
        </span>
      )}
    </header>
  );
}

type NodeProps = {
  item: Unit;
  hue?: string;
  active?: Unit;
  selected?: Unit;
  relation: string;
  show: (key?: string) => void;
  pick: (unit: Unit) => void;
  ref?: Ref<HTMLButtonElement>;
};

function warnings(item: Unit, relation: string, selected?: Unit) {
  if (!selected) return new Set(item.uses.map((to) => flow(item, to)));
  // In a trace, mark only the edges between a neighbor and the selection.
  return new Set([
    relation === 'uses' || relation === 'both' ? flow(selected, item) : undefined,
    relation === 'usedBy' || relation === 'both' ? flow(item, selected) : undefined,
  ]);
}

function edge(item: Unit, relation: string, active?: Unit) {
  if (!active) return;
  if (relation === 'uses') return { arrow: '→', text: `${active.label} uses ${item.label}` };
  if (relation === 'usedBy') return { arrow: '←', text: `${item.label} uses ${active.label}` };
  if (relation === 'both')
    return { arrow: '↔', text: `${active.label} and ${item.label} use each other` };
}

function Node({ item, active, selected, hue, relation, show, pick, ref }: NodeProps) {
  const flags = warnings(item, relation, selected);
  const link = edge(item, relation, active);
  const title = [link?.text, ...flags, item.layer, item.description].filter(Boolean).join('\n');
  return (
    <button
      ref={ref}
      className={`trace ${relation}`}
      type="button"
      title={!link && item.label !== item.name ? `${item.label}\n${title}` : title}
      aria-label={item.label}
      aria-pressed={selected === item}
      aria-description={`${title}\nUsed by ${item.usedBy.length}. Uses ${item.uses.length}.`}
      onPointerEnter={(event) => {
        if (event.pointerType === 'mouse') show(item.key);
      }}
      onPointerLeave={() => {
        show();
      }}
      onFocus={() => {
        show(item.key);
      }}
      onBlur={() => {
        show();
      }}
      onClick={() => {
        pick(item);
      }}
    >
      <span className="direction" aria-hidden="true">
        {link?.arrow ?? <i style={{ background: hue && paint(hue) }} />}
      </span>
      <span className="unit-name">{item.label}</span>
      {item.description && <span className="purpose">{item.description}</span>}
      <small>
        {item.files.length} {item.files.length === 1 ? 'file' : 'files'}
      </small>
      {flags.has('Upward') && <Upward className="upward" titleAccess="Upward dependency" />}
      {flags.has('Cycle') && <Cycle className="cycle" titleAccess="Cycle" />}
    </button>
  );
}

function move(event: KeyboardEvent<HTMLDivElement>) {
  if (!(event.target instanceof HTMLElement) || event.altKey || event.metaKey || event.ctrlKey)
    return;
  if (!event.key.startsWith('Arrow')) return;
  const row = event.target.closest('section');
  const buttons = [...event.currentTarget.querySelectorAll<HTMLElement>('button')];
  const index = buttons.indexOf(event.target);
  const target = {
    ArrowUp: row?.previousElementSibling?.querySelector('button'),
    ArrowDown: row?.nextElementSibling?.querySelector('button'),
    ArrowLeft: buttons[index - 1],
    ArrowRight: buttons[index + 1],
  }[event.key];
  if (target) {
    event.preventDefault();
    target.focus();
  }
}
