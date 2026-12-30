import Arrow from '@mui/icons-material/ArrowForwardRounded';
import Open from '@mui/icons-material/ArrowOutwardRounded';
import Close from '@mui/icons-material/Close';
import Code from '@mui/icons-material/CodeRounded';
import End from '@mui/icons-material/FlagOutlined';
import Loop from '@mui/icons-material/ReplayRounded';
import { IconButton } from '@mui/material';
import { Link } from 'react-router';

import { Notes } from '@/_components/design/notes';
import { SourceReference } from '@/_components/source/reference';
import type { CodeReference, KnowledgeView, Schema } from '@/api/http';
import { documentLink, flowPath, graphPath } from '@/api/routes';

import type { FlowNode } from './layout';
import { Panel } from './styles';

type Props = {
  view: KnowledgeView;
  reload: () => void;
  flow: Schema['Flow'];
  name: string;
  selected: FlowNode;
  visit: number;
  trace?: Schema['FlowTrace'];
};

type Scope = Pick<Props, 'view' | 'name' | 'selected'>;

function referenceGroup({ target }: CodeReference, { view, name, selected }: Scope) {
  const { assertion } = selected.step;
  if ('step' in target)
    return target.step.flow === name && target.step.step === selected.id ? 'This step' : undefined;
  if ('assertion' in target) return target.assertion === assertion ? 'Relationship' : undefined;
  if (view.terms[assertion]?.includes(target.concept))
    return 'Concept · ' + (view.concepts[target.concept]?.name ?? target.concept);
}

function References(props: Scope) {
  const groups = Map.groupBy(props.view.references, (item) => referenceGroup(item, props));
  groups.delete(undefined);
  if (!groups.size) return null;
  return (
    <section>
      <h3>
        <Code /> Code references
      </h3>
      {Array.from(groups, ([label, entries]) => (
        <div key={label}>
          <small>{label}</small>
          {entries.map((link) => (
            <SourceReference key={link.id} link={link} />
          ))}
        </div>
      ))}
    </section>
  );
}

function Transitions({ selected, name, trace, visit, view }: Props) {
  const { exit, set } = selected.step;
  const assignments = Object.entries(set ?? {});
  const frame = trace?.frames[visit];
  return (
    <section>
      {assignments.length > 0 && (
        <>
          <h3>Update state</h3>
          <div className="expressions">
            {assignments.map(([key, value]) => (
              <code key={key}>
                {key} = {value}
              </code>
            ))}
          </div>
          {assignments.length > 1 && <small>All updates use the incoming values.</small>}
        </>
      )}
      {'end' in exit ? (
        <h3 className="outcome">
          <End /> End · {exit.end}
        </h3>
      ) : (
        <>
          <h3>{'branch' in exit ? 'Branch on' : 'Next step'}</h3>
          {'branch' in exit && <code className="condition">{exit.branch.test}</code>}
          {selected.exits.map(({ to, label, loop }) => {
            const taken = frame?.next === to.id;
            return (
              <Link
                className="exit"
                key={to.id}
                to={flowPath(view, name, to.id)}
                replace={false}
                state={taken ? visit + 1 : undefined}
                data-taken={taken}
              >
                {label && <b>{label}</b>}
                <span>{to.id}</span>
                {loop ? <Loop titleAccess="Loop" /> : <Arrow />}
              </Link>
            );
          })}
        </>
      )}
    </section>
  );
}

function Snapshot({ flow, trace, visit, selected, name, view }: Props) {
  if (!trace) return null;
  const frame = trace.frames[visit];
  if (!frame)
    return (
      <section>
        <p>This simulation did not visit this step.</p>
      </section>
    );
  const before = trace.frames[visit - 1]?.state ?? flow.initial;
  const visits = trace.frames.flatMap((item, i) => (item.step === selected.id ? [i] : []));
  const entries = Object.entries(frame.state);
  const updates = entries.filter(
    ([key, value]) => Object.hasOwn(before, key) && before[key] !== value,
  );
  return (
    <section className="snapshot">
      <h3>
        After visit {visit + 1}
        {frame.decision != null && <span>Branch · {frame.decision ? 'Yes' : 'No'}</span>}
      </h3>
      {visits.length > 1 && (
        <div className="repeats">
          <small>Visits here</small>
          {visits.map((index) => (
            <Link
              key={index}
              to={flowPath(view, name, selected.id)}
              replace={false}
              state={index}
              aria-current={index === visit ? 'step' : undefined}
            >
              {index + 1}
            </Link>
          ))}
        </div>
      )}
      {updates.length > 0 ? (
        updates.map(([key, value]) => (
          <div className="change" key={key}>
            <code>{key}</code>
            <span>{before[key]}</span>
            <Arrow />
            <b>{value}</b>
          </div>
        ))
      ) : (
        <p>No values changed on this visit.</p>
      )}
      {entries.length > 0 && (
        <details open={entries.length <= 6}>
          <summary>Full state · {entries.length}</summary>
          <Values entries={entries} />
        </details>
      )}
    </section>
  );
}

function Values({ entries }: { entries: [string, number][] }) {
  return (
    <dl>
      {entries.map(([key, value]) => (
        <div key={key}>
          <dt>{key}</dt>
          <dd>{value}</dd>
        </div>
      ))}
    </dl>
  );
}

export function Inspector(props: Props) {
  const { name, view, flow, selected, trace, reload } = props;
  const id = selected.step.assertion;
  const claim = view.graph.assertions[id];
  const initial = Object.entries(flow.initial);
  const reused = Object.entries(flow.steps).filter(
    ([key, step]) => key !== selected.id && step.assertion === id,
  );
  return (
    <Panel aria-label="Step details">
      <section>
        <header>
          <small>{flow.start === selected.id ? 'Entry step' : 'Step'}</small>
          <IconButton
            className="close"
            title="Close step details"
            aria-label="Close step details"
            size="small"
            component={Link}
            to={flowPath(view, name)}
          >
            <Close />
          </IconButton>
        </header>
        <h2>{selected.id}</h2>
        {claim && (
          <Link className="definition" to={graphPath(view, id)}>
            <span>
              {claim.triple.subject} → <b>{claim.triple.predicate}</b> → {claim.triple.object}
            </span>
            <span>
              View definition <Open />
            </span>
          </Link>
        )}
        {view.stale.includes(id) && <p className="stale">Source document changed or is missing.</p>}
        {reused.length > 0 && (
          <div className="repeats">
            <small>Also used by</small>
            {reused.map(([key]) => (
              <Link to={flowPath(view, name, key)} key={key}>
                {key}
              </Link>
            ))}
          </div>
        )}
      </section>
      <Notes view={view} target={{ step: { flow: name, step: selected.id } }} reload={reload} />
      <Snapshot {...props} />
      <Transitions {...props} />
      <References {...props} />
      {!!claim?.evidence?.length && (
        <section>
          <h3>Evidence</h3>
          {claim.evidence.map(({ document, quote, start }) => (
            <blockquote key={JSON.stringify([document, start])}>
              {quote}
              <a href={documentLink(document)}>
                {document} <Open />
              </a>
            </blockquote>
          ))}
        </section>
      )}
      {!trace && initial.length > 0 && (
        <section>
          <details>
            <summary>Initial state · {initial.length}</summary>
            <Values entries={initial} />
          </details>
        </section>
      )}
    </Panel>
  );
}
