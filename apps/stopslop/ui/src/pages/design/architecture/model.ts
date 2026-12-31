import { normalized } from '@/_components/design/ontology';
import { descriptive, relationships } from '@/_components/design/relationships';

import { membership } from '../containers/layout';
import type { View } from '../model';

export const codeDetails = 'View details and code';

function callers(links: ReturnType<typeof relationships>, stale: Set<string>) {
  const calls = links.filter(
    ({ claim, id }) =>
      !stale.has(id) && ['call', 'invoke'].includes(normalized(claim.triple.predicate)),
  );
  return (surface: string, entry: unknown) =>
    calls
      .filter(
        ({ to, attributes }) =>
          to === surface && Array.isArray(attributes.entries) && attributes.entries.includes(entry),
      )
      .map(({ claim }) => claim.triple.subject);
}

function entities(view: View, links: ReturnType<typeof relationships>, stale: Set<string>) {
  const groups = membership(view);
  const owners = new Map<string, string>();
  for (const {
    id,
    claim: { triple },
  } of links) {
    if (stale.has(id) || !['include', 'own'].includes(normalized(triple.predicate))) continue;
    const owner = triple.subject;
    if (view.graph.entities[owner]?.type === 'Domain') owners.set(triple.object, owner);
  }
  return Object.entries(view.graph.entities).flatMap(([name, entity]) => {
    const id = view.entity_ids[name];
    const props = entity.properties ?? {};
    const description =
      props.result ?? props.purpose ?? props.decision ?? props.trigger ?? props.audience;
    return id
      ? [
          {
            ...entity,
            id,
            name,
            description: typeof description === 'string' ? description : undefined,
            area:
              groups.get(name) ??
              owners.get(name) ??
              (entity.type === 'Domain' ? name : entity.type),
          },
        ]
      : [];
  });
}

export function architecture(view: View) {
  const links = relationships(view).filter(
    ({ claim }) =>
      !claim.proposal &&
      !claim.rule &&
      !claim.triple.negative &&
      (claim.triple.mode ?? descriptive) === descriptive,
  );
  const stale = new Set(view.stale);
  const items = entities(view, links, stale);
  const byId = new Map(items.map((item) => [item.id, item]));
  const clients = callers(links, stale);
  const areas = Map.groupBy(
    items.toSorted(
      (a, b) =>
        a.area.localeCompare(b.area) ||
        a.type.localeCompare(b.type) ||
        a.name.localeCompare(b.name),
    ),
    (item) => item.area,
  );

  function neighborhood(center: (typeof items)[number]) {
    const neighbors = links
      .flatMap(({ id, claim, from, to, attributes, text }) => {
        if (from !== center.id && to !== center.id) return [];
        const incoming = center.id === to;
        const item = byId.get(incoming ? from : to);
        if (!item) return [];
        const predicate = normalized(claim.triple.predicate);
        const label = incoming ? [item.name, text, center.name] : [center.name, text, item.name];
        return [
          {
            id,
            incoming,
            item,
            predicate,
            callers:
              predicate === 'expose' && !stale.has(id) ? clients(from, attributes.entry) : [],
            text,
            label: label.join(' '),
            attributes,
            stale: stale.has(id),
          },
        ];
      })
      .sort(
        (a, b) => a.predicate.localeCompare(b.predicate) || a.item.name.localeCompare(b.item.name),
      );
    const owners = neighbors.filter(
      (link) => link.incoming && (link.predicate === 'own' || link.predicate === 'implement'),
    );
    const incoming = neighbors.filter((link) => link.incoming && !owners.includes(link));
    const outgoing = neighbors.filter((link) => !link.incoming);
    return { owners, incoming, outgoing };
  }

  return { byId, areas, neighborhood, links, stale };
}

export type Model = ReturnType<typeof architecture>;

export type Item = ReturnType<typeof entities>[number];

export type Connection = ReturnType<Model['neighborhood']>['incoming'][number];
