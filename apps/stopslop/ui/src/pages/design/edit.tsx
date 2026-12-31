import { Alert, Button, Dialog, DialogActions, DialogContent, DialogTitle } from '@mui/material';
import { useState } from 'react';
import { Link } from 'react-router';

import { Section } from '@/_components/design/section';
import { type KnowledgeEdit, type Schema, updateKnowledge } from '@/api/http';
import { graphPath } from '@/api/routes';
import { loadError } from '@/store/app';

import { Evidence, Policy } from './details';
import { type DialogChoice, kind, refreshGraph, review, type View, wording } from './model';
import { CodeLinks } from './source';

type Submit = (change: Omit<KnowledgeEdit, 'revision' | 'graph'>, select?: string) => void;

type Props = {
  view: View;
  dialog: DialogChoice;
  close: () => void;
  reload: () => void;
  saved: (id?: string) => void;
};

type BodyProps = Omit<Props, 'reload' | 'saved'> & { submit: Submit };

type ReviewProps = Omit<BodyProps, 'dialog'>;

function Candidate({ view, id, close, submit }: ReviewProps & { id: string }) {
  const candidate = view.graph.pending?.[id];
  if (!candidate) return null;
  const { assertion, conflicts } = candidate;

  function decide(choice: Schema['Decision']) {
    if (choice === 'replace' && !window.confirm('Replace all listed claims with this candidate?'))
      return;
    submit({ decisions: { [id]: choice } }, choice === 'reject' ? undefined : id);
  }

  return (
    <Section>
      <h3>{wording(assertion)}</h3>
      <small>Pending · {kind(assertion)}</small>
      <Evidence claim={assertion} stale={view.stale.includes(id)} />
      {assertion.rule && <Policy rule={assertion.rule} />}
      <strong>Compare with</strong>
      {conflicts.map((key) => {
        const active = view.graph.assertions[key];
        return (
          active && (
            <details key={key}>
              <summary>
                {wording(active)} · {kind(active, view.graph.prerequisites?.[key])}
              </summary>
              <Evidence claim={active} stale={view.stale.includes(key)} />
              {active.rule && <Policy rule={active.rule} />}
              <Link to={graphPath(view, key)} onClick={close}>
                Open current claim
              </Link>
            </details>
          )
        );
      })}
      {!view.version && (
        <div>
          <Button
            onClick={() => {
              decide('keep_both');
            }}
          >
            Keep both
          </Button>
          <Button
            color="error"
            onClick={() => {
              decide('replace');
            }}
          >
            Replace listed claims
          </Button>
          <Button
            onClick={() => {
              decide('reject');
            }}
          >
            Reject candidate
          </Button>
        </div>
      )}
    </Section>
  );
}

function Review(props: ReviewProps) {
  const { view, close } = props;
  const { pending, stale, changed } = review(view);
  return (
    <>
      {pending.map(([id]) => (
        <Candidate key={id} id={id} {...props} />
      ))}
      {!!stale.length && (
        <Section>
          <h3>Evidence to review</h3>
          <p>Check these quotes against the latest source documents.</p>
          {stale.map((id) => {
            const claim = view.graph.assertions[id];
            return (
              claim && (
                <Link key={id} to={graphPath(view, id)} onClick={close}>
                  {wording(claim)} · {kind(claim, view.graph.prerequisites?.[id])}
                </Link>
              )
            );
          })}
        </Section>
      )}
      <CodeLinks links={changed} />
    </>
  );
}

function ProposalRemoval({ view, id, submit }: { view: View; id: string; submit: Submit }) {
  const claim = view.graph.assertions[id];
  if (!claim?.proposal) return <p>This proposal is no longer available.</p>;
  const remaining = new Set(
    Object.entries(view.terms).flatMap(([key, terms]) => (key === id ? [] : terms)),
  );
  const names = Object.entries(view.entity_ids)
    .filter(([, term]) => view.terms[id]?.includes(term) && !remaining.has(term))
    .map(([name]) => name);

  return (
    <Section>
      <h3>{wording(claim)}</h3>
      <p>{claim.proposal}</p>
      {!!names.length && (
        <p>Removing this proposal also removes {names.join(' and ')} from this graph.</p>
      )}
      <Button
        color="error"
        variant="contained"
        onClick={() => {
          const entities = Object.fromEntries(names.map((name) => [name, null]));
          submit({ entities, remove: [id] }, '');
        }}
      >
        Confirm deletion
      </Button>
    </Section>
  );
}

function Body({ view, dialog, submit, close }: BodyProps) {
  if (dialog === 'questions') {
    return (
      <Section as="ol">
        {view.graph.questions?.map((q) => (
          <li key={q}>{q}</li>
        ))}
      </Section>
    );
  }
  if (dialog === 'review') return <Review {...{ view, close, submit }} />;
  return <ProposalRemoval view={view} id={dialog.remove} submit={submit} />;
}

const titles = {
  questions: 'Open questions',
  review: 'Review design changes',
};

export function Editor({ saved, reload, ...props }: Props) {
  const { view, dialog, close } = props;
  const [error, report] = useState('');
  const [busy, saving] = useState(false);
  const submit: Submit = (change, select) => {
    if (!view.graph_name || view.version || busy) return;
    saving(true);
    report('');
    void updateKnowledge({ ...change, revision: view.revision, graph: view.graph_name }).then(
      (receipt) => {
        saved(receipt.assertions[0] ?? select);
      },
      (reason: unknown) => {
        saving(false);
        report(loadError(reason));
      },
    );
  };
  return (
    <Dialog
      open
      fullWidth
      maxWidth="sm"
      onClose={busy ? undefined : close}
      aria-labelledby="graph-dialog"
    >
      <DialogTitle id="graph-dialog">
        {typeof dialog === 'string' ? titles[dialog] : 'Remove proposal?'}
      </DialogTitle>
      <DialogContent dividers aria-busy={busy}>
        {error && (
          <Alert severity="error" action={<Button onClick={reload}>{refreshGraph}</Button>}>
            {error}
          </Alert>
        )}
        <div inert={busy}>
          <Body {...props} submit={submit} />
        </div>
      </DialogContent>
      <DialogActions>
        {busy && <span role="status">Saving…</span>}
        <Button disabled={busy} onClick={close}>
          {dialog === 'questions' || dialog === 'review' ? 'Close' : 'Cancel'}
        </Button>
      </DialogActions>
    </Dialog>
  );
}
