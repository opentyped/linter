import styled from '@emotion/styled';
import { Link } from 'react-router';

import { Notes } from '@/_components/design/notes';
import { propertyValue } from '@/_components/design/relationships';
import { Section } from '@/_components/design/section';
import { SourceReference } from '@/_components/source/reference';
import { graphPath } from '@/api/routes';

import { Attributes, FlowLinks } from '../entities';
import { references, tally, type View } from '../model';
import { CodeLinks } from '../source';
import { type Card, cardsFor, type Display } from './model';

type Selection = { view: View; card: Card; display: Display };

function Rows({ view, card, display }: Selection) {
  const definition = display.rows;
  if (!definition || !card.rows.size) return null;
  const { detail, key: primary, type } = definition;
  const rows = [...card.rows.values()];
  const count = rows.filter((row) => !row.implicit).length;
  return (
    <Fields>
      <h3>
        {tally(count, type.toLowerCase())}
        {primary && !rows.some((row) => row.primary) && <small> · No declared primary key</small>}
      </h3>
      <table aria-label={type}>
        <thead>
          <tr>
            <th>Name</th>
            {detail && <th>{detail.replaceAll('_', ' ')}</th>}
            <th>Details</th>
          </tr>
        </thead>
        <tbody>
          {rows.map((row) => {
            const properties = row.item?.properties ?? {};
            const fields = Object.entries(properties).filter(([name]) => name !== detail);
            return (
              <tr key={row.key}>
                <td>
                  {row.item ? <Link to={graphPath(view, row.item.id)}>{row.key}</Link> : row.key}
                </td>
                {detail && <td>{propertyValue(properties[detail] ?? '—')}</td>}
                <td>
                  {row.primary && <b title="Primary key">PK</b>}
                  {[...row.markers.keys()].map((label) => (
                    <b key={label}>{label}</b>
                  ))}
                  {fields.map(([name, value]) => (
                    <div key={name}>
                      {name.replaceAll('_', ' ')} · {propertyValue(value)}
                    </div>
                  ))}
                  {row.claim && (
                    <Link to={graphPath(view, row.claim)} aria-label={'Evidence for ' + row.key}>
                      Evidence
                    </Link>
                  )}
                </td>
              </tr>
            );
          })}
        </tbody>
      </table>
    </Fields>
  );
}

function Connections({ view, card, display }: Selection) {
  const groups = Map.groupBy(card.related, (entry) => entry.item.type);
  const types = [...groups.keys()].sort((a, b) => a.localeCompare(b));
  const order = [display.card, ...types.filter((type) => type !== display.card)];
  return order.map((type) => {
    const entries = groups.get(type);
    if (!entries) return null;
    return (
      <Section key={type}>
        <h3>
          {type} <small> · {entries.length}</small>
        </h3>
        {entries
          .toSorted((a, b) => a.item.name.localeCompare(b.item.name))
          .map(({ item, link }) => (
            <div key={link.id}>
              <Link to={graphPath(view, item.id)}>
                <strong>{item.name}</strong>
              </Link>
              <div>
                <Link to={graphPath(view, link.id)}>
                  {link.from === card.id ? 'Outgoing' : 'Incoming'} · {link.text}
                  {link.pairs.length > 0 && ' · ' + link.pairs.join(' · ')}
                </Link>
              </div>
              <Attributes properties={link.attributes} />
              {type !== display.card && <Attributes properties={item.properties} />}
            </div>
          ))}
      </Section>
    );
  });
}

type Props = { view: View; display: Display; id: string; reload: () => void };

export function CardDetails({ view, display, id, reload }: Props) {
  const card = cardsFor(view, display).get(id);
  if (!card) return null;
  const links = references(view, id);
  const ranges = links.filter((link) => link.anchor.line && link.anchor.end_line);
  const code = links.filter((link) => !ranges.includes(link));
  const properties = Object.fromEntries(
    Object.entries(card.properties).filter(
      ([name]) => name !== card.list && name !== display.rows?.key,
    ),
  );
  return (
    <>
      <Section>
        <h2>{card.name}</h2>
        <Attributes properties={properties} />
        {ranges.map((link) => (
          <SourceReference key={link.id} link={link} />
        ))}
      </Section>
      <Rows {...{ view, card, display }} />
      <Connections {...{ view, card, display }} />
      <CodeLinks links={code} />
      <FlowLinks {...{ view, id }} />
      <Notes view={view} target={{ concept: id }} reload={reload} />
    </>
  );
}

const Fields = styled(Section)`
  table {
    width: 100%;
    border-collapse: collapse;
    font-size: 12px;
  }
  td,
  th {
    text-align: left;
    padding: 6px 6px 6px 0;
    border-bottom: 1px solid var(--line);
  }
  th {
    text-transform: capitalize;
    color: var(--soft);
    font-weight: 500;
  }
  td:first-of-type {
    width: 37%;
  }
  td:nth-of-type(2) {
    font-size: 11px;
    color: var(--soft);
  }
  b {
    font-size: 10px;
    font-weight: 600;
    display: inline-block;
    margin-right: 5px;
    border: 1px solid var(--line);
    border-radius: 4px;
    padding: 0 3px;
  }
`;
