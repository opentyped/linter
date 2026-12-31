import { Section } from '@/_components/design/section';
import { SourceReference } from '@/_components/source/reference';
import type { CodeReference } from '@/api/http';

export function CodeLinks({ links }: { links: CodeReference[] }) {
  if (!links.length) return null;
  return (
    <Section>
      <h3>Implementation</h3>
      {links.map((link) => (
        <SourceReference key={link.id} link={link} />
      ))}
    </Section>
  );
}
