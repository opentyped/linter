import Back from '@mui/icons-material/ArrowBack';
import Next from '@mui/icons-material/ChevronRight';
import Close from '@mui/icons-material/Close';
import More from '@mui/icons-material/OpenInNewOutlined';
import { Button, IconButton } from '@mui/material';
import { Link } from 'react-router';

import { graphPath } from '@/api/routes';

import { reviewSource, type View } from '../model';
import { Panel } from '../styles';
import { Index } from './frames';
import type { Edge } from './layout';
import { codeDetails, type Connection, type Item, type Model } from './model';

export type Selection = { area: string; item?: string } | { edge: string };

type Action = { select: (id: string) => void };
type Props = Action & {
  inspect: (choice?: Selection) => void;
  view: View;
  model: Model;
  choice: Selection;
  edges: Edge[];
};

function Pairs({ edge, view }: { edge: Edge; view: View }) {
  return (
    <Index>
      <h2>
        {edge.from} → {edge.to}
      </h2>
      {edge.relations.map(({ id, source, target, text, note }) => (
        <Link to={graphPath(view, id)} key={id}>
          <div>
            <b>{source.name}</b> {text} <b>{target.name}</b> <More />
          </div>
          {typeof note === 'string' && <small>{note}</small>}
        </Link>
      ))}
    </Index>
  );
}

function Member({ item, select }: Action & { item: Item }) {
  return (
    <button
      type="button"
      onClick={() => {
        select(item.id);
      }}
    >
      <span>{item.name}</span>
      <Next />
    </button>
  );
}

function Members({
  model,
  area,
  view,
  select,
}: Action & { model: Model; area: string; view: View }) {
  const groups = Map.groupBy(model.areas.get(area) ?? [], (item) => item.type);
  const domain = groups.get('Domain')?.find((item) => item.name === area);
  return (
    <Index>
      <h2>{area}</h2>
      {domain && (
        <>
          <p>{domain.description}</p>
          <Link to={graphPath(view, domain.id)}>
            Domain details and code <More />
          </Link>
        </>
      )}
      {[...groups].map(([type, list]) => {
        const items = list.filter((item) => item.id !== domain?.id);
        if (!items.length) return null;
        return (
          <section key={type}>
            <h3>
              {type}s <span>{items.length}</span>
            </h3>
            {items.map((item) => (
              <Member key={item.id} {...{ select, item }} />
            ))}
          </section>
        );
      })}
    </Index>
  );
}

function Dependencies({ links, view, title }: { links: Connection[]; view: View; title: string }) {
  if (!links.length) return null;
  return (
    <section>
      <h3>
        {title} <span>{links.length}</span>
      </h3>
      <div className="packages">
        {links.map(({ id, item, attributes, stale }) => (
          <Link
            to={graphPath(view, id)}
            key={id}
            title={typeof attributes.reason === 'string' ? attributes.reason : undefined}
          >
            {item.name}
            {attributes.scope === 'test' && ' (test)'}
            {attributes.scope === 'build' && ' (build)'}
            {stale && reviewSource}
          </Link>
        ))}
      </div>
    </section>
  );
}

function Package({ item, view, model, select }: Action & { item: Item; view: View; model: Model }) {
  const { incoming, outgoing } = model.neighborhood(item);
  const uses = (c: Connection) => c.predicate === 'depend on';
  const rest = Map.groupBy(
    outgoing.filter((link) => !uses(link)),
    (link) => link.text,
  );
  return (
    <Index>
      <h2>{item.name}</h2>
      <p>{item.description}</p>
      <Link to={graphPath(view, item.id)}>
        {codeDetails} <More />
      </Link>
      <Dependencies links={incoming.filter(uses)} title="Used by" view={view} />
      <Dependencies links={outgoing.filter(uses)} title="Depends on" view={view} />
      {[...rest].map(([label, links]) => (
        <section key={label}>
          <h3>
            {label} <span>{links.length}</span>
          </h3>
          {links.map((link) => (
            <Member key={link.id} select={select} item={link.item} />
          ))}
        </section>
      ))}
    </Index>
  );
}

export function Inspector({ view, model, choice, edges, select, inspect }: Props) {
  const edge = 'edge' in choice ? edges.find((e) => e.key === choice.edge) : undefined;
  const area = 'area' in choice ? choice.area : undefined;
  const item = 'item' in choice && choice.item ? model.byId.get(choice.item) : undefined;
  return (
    <Panel aria-label="Code selection">
      <header>
        {item ? (
          <Button
            size="small"
            startIcon={<Back />}
            onClick={() => {
              inspect({ area: item.area });
            }}
          >
            {item.area}
          </Button>
        ) : edge ? (
          'Connections'
        ) : (
          'Group'
        )}
        <IconButton
          title="Close selection"
          onClick={() => {
            inspect();
          }}
          size="small"
          sx={{ ml: 'auto' }}
        >
          <Close fontSize="small" />
        </IconButton>
      </header>
      {edge && <Pairs {...{ edge, view }} />}
      {item && <Package {...{ select, item, view, model }} />}
      {!item && area && <Members {...{ select, area, view, model }} />}
    </Panel>
  );
}
