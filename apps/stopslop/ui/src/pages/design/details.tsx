import Tree from '@mui/icons-material/AccountTreeOutlined';
import Arrow from '@mui/icons-material/ArrowForward';
import Close from '@mui/icons-material/Close';
import File from '@mui/icons-material/DescriptionOutlined';
import Note from '@mui/icons-material/StickyNote2Outlined';
import { Alert, Button, IconButton } from '@mui/material';
import { Fragment } from 'react';
import { Link } from 'react-router';

import { Notes } from '@/_components/design/notes';
import { Section } from '@/_components/design/section';
import type { Schema } from '@/api/http';
import { documentLink, flowPath, graphPath } from '@/api/routes';

import {
  type Claim,
  type DialogChoice,
  kind,
  references,
  review,
  type Row,
  tally,
  tone,
  uses,
  type View,
  wording,
} from './model';
import { ConceptCode, RelatedStatements } from './related';
import { CodeLinks } from './source';
import { Tag } from './styles';

const operators = { eq: '=', ne: '≠', gt: '>', ge: '≥', lt: '<', le: '≤' };

function comparison({ field, op, value, unit }: Schema['Test']) {
  return [field, operators[op], value, unit].filter(Boolean).join(' ');
}

export function Policy({ rule }: { rule: Schema['Rule'] }) {
  const conditions = rule.any?.map((group) => group.map(comparison).join(' and '));
  return (
    <Section>
      <h3>Policy</h3>
      <dl>
        <dt>Effect</dt>
        <dd>
          {rule.effect} <code>{rule.target}</code>
          {rule.value && ' = ' + rule.value}
        </dd>
        {rule.trigger && (
          <>
            <dt>On</dt>
            <dd>{rule.trigger}</dd>
          </>
        )}
        {rule.after && (
          <>
            <dt>After</dt>
            <dd>{rule.after}</dd>
          </>
        )}
        {rule.before && (
          <>
            <dt>Before</dt>
            <dd>{rule.before}</dd>
          </>
        )}
        {!!conditions?.length && (
          <>
            <dt>When</dt>
            <dd>
              {conditions.map((line, i) => (
                <p key={i}>
                  {i > 0 && 'or '}
                  {line}
                </p>
              ))}
            </dd>
          </>
        )}
        {!!rule.unless?.length && (
          <>
            <dt>Unless</dt>
            <dd>{rule.unless.map(comparison).join(' or ')}</dd>
          </>
        )}
      </dl>
    </Section>
  );
}

export function Evidence({ claim, stale }: { claim: Claim; stale: boolean }) {
  if (claim.proposal) {
    return (
      <Section>
        <h3>Proposal rationale</h3>
        <p>{claim.proposal}</p>
        <small>This suggestion has no source citation and cannot run in a flow.</small>
      </Section>
    );
  }
  return (
    <Section>
      <h3>Evidence</h3>
      {stale && (
        <Alert severity="warning">A source changed or is missing. Review the saved quotes.</Alert>
      )}
      {claim.evidence?.map(({ document, quote, revision, start }, i) => (
        <blockquote key={i}>
          <p>{quote}</p>
          <footer>
            <a href={documentLink(document)}>
              <File />
              {document}
            </a>
            <small title={revision}>
              Byte {start} · {revision.slice(0, 7)}
            </small>
          </footer>
        </blockquote>
      ))}
    </Section>
  );
}

type Selection = { view: View; id: string };

function Members({ view, id, row }: Selection & { row: Row }) {
  return (
    <Section>
      <h3>
        {row.members.length} claims at depth {view.projection.depth}
      </h3>
      <nav className="members" aria-label="Individual claims">
        {row.members.map((member) => {
          const claim = view.graph.assertions[member];
          if (!claim) return null;
          const condition = claim.rule?.any?.[0]?.[0];
          return (
            <Link
              key={member}
              to={graphPath(view, member)}
              aria-current={member === id || undefined}
            >
              {view.notes.some(
                ({ target }) => 'assertion' in target && target.assertion === member,
              ) && <Note titleAccess="Has notes" />}
              {wording(claim)}
              <small>
                {kind(claim, view.graph.prerequisites?.[member])} ·{' '}
                {condition ? comparison(condition) : member.slice(0, 8)}
              </small>
            </Link>
          );
        })}
      </nav>
    </Section>
  );
}

function Terms({ view, id, claim }: Selection & { claim: Claim }) {
  const { subject, predicate, object, participants, negative } = claim.triple;
  return (
    <Section>
      <h2 className="sentence">
        {[subject, predicate, object].map((word, i) => {
          const term = view.terms[id]?.[i];
          const text = i === 1 && negative ? 'not ' + word : word;
          return (
            <Fragment key={i}>
              {i > 0 && <Arrow />}
              {term && (
                <Link title={`Explore ${word}`} to={graphPath(view, term)}>
                  {text}
                </Link>
              )}
            </Fragment>
          );
        })}
      </h2>
      {!!participants?.length && (
        <dl>
          {participants.map(({ role, entity }, index) => (
            <Fragment key={index}>
              <dt>{role}</dt>
              <dd>{entity}</dd>
            </Fragment>
          ))}
        </dl>
      )}
    </Section>
  );
}

function Concept({
  concept,
  view,
  id,
  reload,
}: Selection & { concept: Schema['Concept']; reload: () => void }) {
  const license = view.projection.vocabulary_license;
  const { name, gloss, paths, broader } = concept;
  return (
    <>
      <Section>
        <h2>{name}</h2>
        {broader && <small>Broader meaning of “{broader}”</small>}
        {gloss && <p>{gloss}</p>}
      </Section>
      <Notes view={view} target={{ concept: id }} reload={reload} />
      <RelatedStatements key={id} view={view} id={id} />
      <CodeLinks view={view} links={references(view, id)} />
      <Section>
        <h3>Ancestry</h3>
        {!paths.length && <small>No word sense selected for this term.</small>}
        {paths.map((path, i) => (
          <details key={i} open={i === 0}>
            <summary>
              {path.at(-1)?.label} · {tally(path.length, 'level')}
            </summary>
            <ol>
              {path.map(({ label, id }) => (
                <li key={id} title={id}>
                  {label}
                </li>
              ))}
            </ol>
          </details>
        ))}
        {!!paths.length && (
          <details>
            <summary>Open English WordNet · License</summary>
            <small style={{ whiteSpace: 'pre-wrap', overflowWrap: 'anywhere' }}>{license}</small>
          </details>
        )}
      </Section>
    </>
  );
}

function Connections({ view, id }: Selection) {
  const steps = uses(view, id);
  const gates = view.graph.prerequisites ?? {};
  const actions = Object.keys(gates).filter((key) => gates[key]?.includes(id));
  const links = [
    { label: 'Prerequisites', ids: gates[id] ?? [] },
    { label: 'Required for', ids: actions },
  ];
  return (
    <>
      {links.map(
        ({ label, ids }) =>
          ids.length > 0 && (
            <Section key={label}>
              <h3>{label}</h3>
              {ids.map((key) => {
                const claim = view.graph.assertions[key];
                return (
                  claim && (
                    <Link key={key} to={graphPath(view, key)}>
                      {wording(claim)} · {kind(claim, gates[key])}
                    </Link>
                  )
                );
              })}
            </Section>
          ),
      )}
      {!!steps.length && (
        <Section>
          <h3>Used in flows</h3>
          {steps.map(({ flow, step }) => (
            <Link key={JSON.stringify([flow, step])} to={flowPath(view, flow, step)}>
              <Tree /> {flow} / {step}
            </Link>
          ))}
        </Section>
      )}
    </>
  );
}

type Props = Selection & { row?: Row; open: (dialog: DialogChoice) => void; reload: () => void };

function Statement({ view, id, row, open, claim, reload }: Props & { claim: Claim }) {
  return (
    <>
      {row && row.members.length > 1 && <Members {...{ view, row, id }} />}
      <Terms {...{ view, id, claim }} />
      <Notes view={view} target={{ assertion: id }} reload={reload} />
      {review(view).disputed.has(id) && (
        <Button
          color="warning"
          onClick={() => {
            open('review');
          }}
        >
          Review competing claim
        </Button>
      )}
      <Evidence claim={claim} stale={view.stale.includes(id)} />
      {claim.rule && <Policy rule={claim.rule} />}
      <Connections {...{ view, id }} />
      <CodeLinks view={view} links={references(view, id)} />
      <ConceptCode view={view} id={id} />
    </>
  );
}

export function Details({ view, id, row, open, reload }: Props) {
  const claim = view.graph.assertions[id];
  const concept = view.concepts[id];
  const label = claim
    ? kind(claim, view.graph.prerequisites?.[id])
    : concept?.pos === 'v'
      ? 'Verb'
      : 'Noun';
  return (
    <>
      <header>
        <Tag data-tone={claim && tone(claim)}>{label}</Tag>
        <details key={id} className="identity">
          <summary>{claim ? 'Assertion' : 'Concept'} ID</summary>
          <code>{id}</code>
        </details>
        <IconButton
          title="Close graph details"
          aria-label="Close graph details"
          component={Link}
          to={graphPath(view)}
          size="small"
        >
          <Close fontSize="small" />
        </IconButton>
      </header>
      {concept && <Concept {...{ concept, view, id, reload }} />}
      {claim && <Statement {...{ view, id, row, open, claim, reload }} />}
      {!view.version && claim?.proposal && (
        <Section>
          <Button
            color="error"
            onClick={() => {
              open({ remove: id });
            }}
          >
            Delete proposal
          </Button>
        </Section>
      )}
    </>
  );
}
