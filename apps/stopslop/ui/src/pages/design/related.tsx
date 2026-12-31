import Note from '@mui/icons-material/StickyNote2Outlined';
import { Button } from '@mui/material';
import { useState } from 'react';
import { Link } from 'react-router';

import { Section } from '@/_components/design/section';
import { SourceReference } from '@/_components/source/reference';
import { graphPath } from '@/api/routes';

import { type Claim, kind, references, reviewSource, type View, wording } from './model';

type Selection = { view: View; id: string };
type Item = { key: string; claim: Claim; text: string };

const preview = 4;

function Statements({ view, label, items }: { view: View; label: string; items: Item[] }) {
  const [limit, setLimit] = useState(preview);
  const remaining = items.length - limit;
  return (
    <Section as="nav" aria-label={label}>
      <h3>
        {label} · {items.length}
      </h3>
      {items.slice(0, limit).map(({ key, claim, text }) => {
        const source = claim.evidence?.[0]?.document;
        const noted = view.notes.some(
          ({ target }) => 'assertion' in target && target.assertion === key,
        );
        return (
          <Link key={key} to={graphPath(view, key)}>
            {noted && <Note titleAccess="Has notes" />}
            {text}
            <br />
            <small>
              {kind(claim, view.graph.prerequisites?.[key])}
              {source && ' · ' + source}
              {view.stale.includes(key) && reviewSource}
            </small>
          </Link>
        );
      })}
      {items.length > preview && (
        <div>
          {remaining > 0 && (
            <Button
              onClick={() => {
                setLimit(limit + 10);
              }}
            >
              Show more ({remaining} left)
            </Button>
          )}
          {limit > preview && (
            <Button
              onClick={() => {
                setLimit(preview);
              }}
            >
              Show fewer
            </Button>
          )}
        </div>
      )}
    </Section>
  );
}

export function RelatedStatements({ view, id }: Selection) {
  // Match concrete terms even when the map groups several meanings into one edge.
  const matches = Object.entries(view.graph.assertions)
    .filter(([key]) => view.terms[key]?.includes(id))
    .map(([key, claim]) => ({ key, claim, text: wording(claim) }))
    .sort((a, b) => a.text.localeCompare(b.text));
  return (
    <>
      {['Outgoing', 'Uses as a verb', 'Incoming'].map((label, position) => {
        const items = matches.filter(({ key }) => view.terms[key]?.[position] === id);
        return items.length ? <Statements key={label} {...{ view, label, items }} /> : null;
      })}
    </>
  );
}

export function ConceptCode({ view, id }: Selection) {
  const groups = [...new Set(view.terms[id])]
    .map((term) => ({ term, links: references(view, term) }))
    .filter(({ links }) => links.length > 0);
  if (!groups.length) return null;
  return (
    <Section>
      <h3>Code linked to concepts</h3>
      {groups.map(({ term, links }) => (
        <div key={term} className="code-link">
          <Link to={graphPath(view, term)}>{view.concepts[term]?.name ?? term}</Link>
          {links.map((link) => (
            <SourceReference key={link.id} link={link} />
          ))}
        </div>
      ))}
    </Section>
  );
}
