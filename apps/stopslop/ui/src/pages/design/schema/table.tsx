import styled from '@emotion/styled';
import { Link } from 'react-router';

import { Notes } from '@/_components/design/notes';
import { Section } from '@/_components/design/section';
import { SourceReference } from '@/_components/source/reference';
import type { KnowledgeEntity } from '@/api/http';
import { graphPath } from '@/api/routes';

import { Attributes, FlowLinks } from '../entities';
import { references, tally, type View } from '../model';
import { CodeLinks } from '../source';
import { applicationJoin, names as columnNames, type Part, parts } from './model';

function columnConstraints(properties: Record<string, unknown>) {
  const { nullable, generation, implicit } = properties;
  const labels = [
    implicit && 'Implicit',
    generation,
    nullable === true && 'Nullable',
    nullable === false && !generation && 'Not null',
    typeof properties.default === 'string' && 'Default ' + properties.default,
  ];
  return labels.filter(Boolean).join(' · ');
}

type ColumnsProps = { view: View; items: Part[]; names: string[]; primary: string[] };

function Columns({ view, items, names, primary }: ColumnsProps) {
  const fields = new Map(
    items.filter((item) => item.kind === 'have').map((item) => [item.roles.column, item]),
  );
  const keys = new Set(
    items
      .filter((item) => !item.incoming && item.kind === 'reference')
      .flatMap((item) => columnNames(item.roles.columns)),
  );
  const count = names.filter((name) => !fields.get(name)?.properties.implicit).length;
  return (
    <Fields>
      <h3>
        {tally(count, 'column')}
        {!primary.length && <small> · No declared primary key</small>}
      </h3>
      <table aria-label="Columns">
        <thead>
          <tr>
            <th>Name</th>
            <th>Type</th>
            <th>Constraints</th>
          </tr>
        </thead>
        <tbody>
          {names.map((name) => {
            const column = fields.get(name);
            const attributes = column?.properties ?? {};
            return (
              <tr key={name}>
                <td>
                  {column ? (
                    <Link to={graphPath(view, column.key)}>
                      <code>{name}</code>
                    </Link>
                  ) : (
                    <code>{name}</code>
                  )}
                </td>
                <td>{typeof attributes.data_type === 'string' ? attributes.data_type : '—'}</td>
                <td>
                  {primary.includes(name) && <b title="Primary key">PK</b>}
                  {keys.has(name) && <b title="Foreign key">FK</b>}
                  {columnConstraints(attributes)}
                </td>
              </tr>
            );
          })}
        </tbody>
      </table>
    </Fields>
  );
}

function Joins({ view, items }: { view: View; items: Part[] }) {
  const joins = items.filter((item) => item.kind === 'reference' || item.kind === 'match');
  if (!joins.length) return null;
  return (
    <Section>
      <h3>Linked tables</h3>
      {joins.map(({ name, key, id, incoming, roles, kind, pairs }) => {
        const fk = kind === 'reference';
        const action = fk
          ? 'On delete ' + String(roles.on_delete) + ' · On update ' + String(roles.on_update)
          : applicationJoin;
        return (
          <div key={id}>
            <Link to={graphPath(view, key)}>
              <code>{name}</code>
            </Link>
            <div>
              <Link to={graphPath(view, id)}>
                {incoming ? 'Incoming' : 'Outgoing'} ·{' '}
                {pairs.join(' · ') || columnNames(roles.columns).join(', ')}
              </Link>
            </div>
            <small>{action}</small>
          </div>
        );
      })}
    </Section>
  );
}

function definition({ properties, roles, kind, pairs }: Part) {
  if (kind === 'constrain') return String(properties.expression);
  if (kind === 'index') {
    const columns = columnNames(roles.columns).join(', ');
    const where = typeof properties.predicate === 'string' ? ' WHERE ' + properties.predicate : '';
    return (properties.unique ? 'UNIQUE ' : '') + '(' + columns + ')' + where;
  }
  return pairs.join(' · ');
}

function Resources({ view, items }: { view: View; items: Part[] }) {
  const extra = items.filter(
    (item) => !['reference', 'match', 'have', 'contain'].includes(item.kind),
  );
  if (!extra.length) return null;
  return (
    <Section>
      {[...new Set(extra.map((item) => item.type))].sort().map((type) => {
        const rows = extra.filter((item) => item.type === type);
        return (
          <div key={type}>
            <h3>
              {type === 'Index' ? 'Indexes' : type + 's'} <small>{rows.length}</small>
            </h3>
            {rows.map((item) => (
              <div key={item.id} className="code-link">
                <Link to={graphPath(view, item.key)}>
                  <code>{item.kind === 'constrain' ? definition(item) : item.name}</code>
                </Link>
                <Link to={graphPath(view, item.id)}>
                  <small>
                    {item.kind === 'constrain'
                      ? 'Applies to ' + columnNames(item.roles.columns).join(', ')
                      : definition(item) || item.text}
                  </small>
                </Link>
              </div>
            ))}
          </div>
        );
      })}
    </Section>
  );
}

type Props = { view: View; id: string; name: string; entity: KnowledgeEntity; reload: () => void };

export function Table({ view, id, name, entity, reload }: Props) {
  const items = parts(view, id);
  const links = references(view, id);
  const schema = links.filter((link) => link.anchor.line && link.anchor.end_line);
  const code = links.filter((link) => !schema.includes(link));
  const { columns, primary_key, purpose, storage, ...other } = entity.properties ?? {};
  const database = items.find((item) => item.kind === 'contain');
  return (
    <>
      <Section>
        <h2>{name}</h2>
        {typeof purpose === 'string' && <p>{purpose}</p>}
        <small>
          {database && <Link to={graphPath(view, database.key)}>{database.name}</Link>}
          {database && !!storage && ' · '}
          {typeof storage === 'string' && storage}
        </small>
        {schema.map((link) => (
          <SourceReference key={link.id} link={link} />
        ))}
        <Attributes properties={other} />
      </Section>
      <Columns
        {...{ view, items }}
        names={columnNames(columns)}
        primary={columnNames(primary_key)}
      />
      <Joins {...{ view, items }} />
      <Resources {...{ view, items }} />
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
