import { Link } from 'react-router';

import { Section } from '@/_components/design/section';
import { SourceReference } from '@/_components/source/reference';
import type { CodeReference, KnowledgeView } from '@/api/http';
import { flowPath } from '@/api/routes';

export function CodeLinks({ view, links }: { view: KnowledgeView; links: CodeReference[] }) {
  if (!links.length) return null;
  return (
    <Section>
      <h3>Implementation</h3>
      {links.map((link) => {
        const { target } = link;
        return (
          <div className="code-link" key={link.id}>
            {'step' in target && (
              <Link to={flowPath(view, target.step.flow, target.step.step)}>
                {target.step.flow} / {target.step.step}
              </Link>
            )}
            <SourceReference link={link} />
          </div>
        );
      })}
    </Section>
  );
}
