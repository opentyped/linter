import Flow from '@mui/icons-material/AltRouteOutlined';
import { Fragment } from 'react';
import { Link } from 'react-router';

import { propertyValue } from '@/_components/design/relationships';
import { Section } from '@/_components/design/section';
import { flowPath } from '@/api/routes';

import { uses, type View } from './model';

export function Attributes({ properties }: { properties?: Record<string, unknown> }) {
  const values = Object.entries(properties ?? {});
  if (!values.length) return null;
  return (
    <dl>
      {values.map(([key, value]) => (
        <Fragment key={key}>
          <dt>{key.replaceAll('_', ' ')}</dt>
          <dd>{propertyValue(value)}</dd>
        </Fragment>
      ))}
    </dl>
  );
}

export function entityFor(view: View, id: string) {
  const name = Object.keys(view.entity_ids).find((key) => view.entity_ids[key] === id);
  if (name) return view.graph.entities[name];
}

export function FlowLinks({ view, id }: { view: View; id: string }) {
  const steps = uses(view, id);
  if (!steps.length) return null;
  return (
    <Section as="nav" aria-label="Used in flows">
      <h3>Used in flows</h3>
      {steps.map(({ flow, step }) => (
        <Link key={JSON.stringify([flow, step])} to={flowPath(flow, step)}>
          <Flow /> {flow} / {step}
        </Link>
      ))}
    </Section>
  );
}
