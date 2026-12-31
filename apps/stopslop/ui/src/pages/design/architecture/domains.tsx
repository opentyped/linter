import Next from '@mui/icons-material/ChevronRight';
import Folder from '@mui/icons-material/FolderOutlined';
import Domain from '@mui/icons-material/HubOutlined';
import { type ReactNode, useMemo, useState } from 'react';

import { Canvas } from '@/_components/design/canvas';

import { Arrow } from '../arrow';
import type { View } from '../model';
import { Board, Legend } from './frames';
import { Inspector, type Selection } from './inspector';
import { type Edge, type Frame, type Layout, layout } from './layout';
import type { Model } from './model';

type Interactions = {
  inspect: (choice?: Selection) => void;
  highlight: (hover?: Selection) => void;
};

function scope({ highlight }: Interactions, choice: Selection) {
  return {
    onFocus: () => {
      highlight(choice);
    },
    onMouseEnter: () => {
      highlight(choice);
    },
    onMouseLeave: () => {
      highlight();
    },
    onBlur: () => {
      highlight();
    },
  };
}

function Area({
  frame,
  active,
  related,
  select,
  ...actions
}: Interactions & {
  frame: Frame;
  active: boolean;
  related: Set<string>;
  select: (id: string) => void;
}) {
  const { name, box, rows, domain, summary, more } = frame;
  const Icon = domain ? Domain : Folder;
  const browse = () => {
    actions.inspect({ area: name });
  };
  return (
    <section
      aria-label={name}
      data-active={active}
      style={{ left: box.x, top: box.y, width: box.width, height: box.height }}
    >
      <button
        type="button"
        className="heading"
        aria-label={'Browse ' + name}
        onClick={browse}
        {...scope(actions, { area: name })}
        title={domain?.description ?? summary}
      >
        <Icon />
        <strong>{name}</strong>
        <small>{summary}</small>
        <Next />
      </button>
      {rows.length > 0 && (
        <div className="members">
          {rows.map((item) => (
            <button
              type="button"
              key={item.id}
              title={item.description}
              data-related={related.has(item.id)}
              data-kind={item.type}
              onClick={() => {
                select(item.id);
              }}
              {...scope(actions, { area: name, item: item.id })}
            >
              {item.name}
            </button>
          ))}
          {more > 0 && (
            <button
              type="button"
              className="more"
              onClick={browse}
              {...scope(actions, { area: name })}
              aria-label={'Show all of ' + name}
            >
              +{more} more
            </button>
          )}
        </div>
      )}
    </section>
  );
}

function selection(plan: Layout, choice?: Selection) {
  const area = choice && 'area' in choice ? choice.area : undefined;
  const item = choice && 'item' in choice ? choice.item : undefined;
  const edge = choice && 'edge' in choice ? choice.edge : undefined;
  const touches = ({ source, target }: Layout['relations'][number]) =>
    source.id === item || target.id === item;
  const active = plan.edges.filter((link) => {
    if (edge) return link.key === edge;
    if (item) return link.relations.some(touches);
    return link.from === area || link.to === area;
  });
  const related = new Set<string>();
  const frames = new Set([area]);
  const relations = item
    ? plan.relations.filter(touches)
    : active.flatMap((link) => link.relations);
  for (const { source, target } of relations) {
    frames.add(source.area);
    frames.add(target.area);
    related.add(source.id);
    related.add(target.id);
  }
  if (item) related.add(item);
  return { active, related, frames };
}

function Wire({ edge, active, ...actions }: Interactions & { edge: Edge; active: boolean }) {
  const choice = { edge: edge.key };
  const title = edge.from + ' → ' + edge.to;
  return (
    <g
      role="button"
      tabIndex={0}
      aria-label={title}
      data-runtime={edge.dependency}
      data-shortcut={edge.shortcut}
      data-active={active}
      {...scope(actions, choice)}
      onClick={() => {
        actions.inspect(choice);
      }}
      onKeyDown={(e) => {
        if (e.key === 'Enter' || e.key === ' ') {
          e.preventDefault();
          actions.inspect(choice);
        }
      }}
    >
      <title>{title}</title>
      <Arrow path={edge.path} hitWidth={10} />
    </g>
  );
}

type Settings = {
  select: (id: string) => void;
  plan: Layout;
  choice?: Selection;
  inspect: Interactions['inspect'];
};

function Drawing({ plan, choice, inspect, select }: Settings) {
  const [hover, highlight] = useState<Selection>();
  const { active, related, frames } = selection(plan, hover ?? choice);
  return (
    <Board data-compact={plan.compact} data-highlight={!!(hover ?? choice)}>
      <svg width={plan.width} height={plan.height}>
        {plan.edges.map((edge) => (
          <Wire key={edge.key} {...{ edge, inspect, highlight }} active={active.includes(edge)} />
        ))}
      </svg>
      {plan.frames.map((frame) => (
        <Area
          key={frame.name}
          {...{ inspect, select, frame, related, highlight }}
          active={frames.has(frame.name)}
        />
      ))}
    </Board>
  );
}

type Props = {
  model: Model;
  view: View;
  focus: string;
  select: (id: string) => void;
  controls: ReactNode;
  choice?: Selection;
  inspect: Interactions['inspect'];
};

export function Domains({ model, view, select, controls, focus, choice, inspect }: Props) {
  const plans = useMemo(
    () => ({ large: layout(model, false), small: layout(model, true) }),
    [model],
  );
  const evidence = focus && plans.large.edges.find((e) => e.relations.some((f) => f.id === focus));
  const selected = evidence ? { edge: evidence.key } : choice;
  return (
    <>
      <Canvas
        label={view.graph_name}
        controls={
          <>
            {controls}
            <Legend aria-label="Domain legend">
              <i /> Runtime dependency <i /> Accesses data
            </Legend>
          </>
        }
      >
        {(width) => {
          const plan = width < 700 ? plans.small : plans.large;
          return {
            width: plan.width,
            height: plan.height,
            content: <Drawing {...{ plan, select, inspect }} choice={selected} />,
          };
        }}
      </Canvas>
      {choice && !focus && (
        <Inspector
          key={JSON.stringify(choice)}
          {...{ view, model, select, choice, inspect }}
          edges={plans.large.edges}
        />
      )}
    </>
  );
}
