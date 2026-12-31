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
import type { Schema } from '@/api/http';
import { flowPath, graphPath } from '@/api/routes';

import type { FlowNode, FlowView } from './layout';
import { Panel } from './styles';

type Props = {
  view: FlowView;
  reload: () => void;
  selected: FlowNode;
  visit: number;
  trace?: Schema['FlowTrace'];
};

function References({ view, selected }: Props) {
  const links = view.references.filter(
    ({ target }) =>
      'step' in target && target.step.flow === view.name && target.step.step === selected.id,
  );
  if (!links.length) return null;
  return (
    <section>
      <h3>
        <Code /> Code references
      </h3>
      {links.map((link) => (
        <SourceReference key={link.id} link={link} />
      ))}
    </section>
  );
}

function Transitions({ selected, trace, visit, view }: Props) {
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
                to={flowPath(view.name, to.id)}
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

function Snapshot({ trace, visit, selected, view }: Props) {
  if (!trace) return null;
  const frame = trace.frames[visit];
  if (!frame)
    return (
      <section>
        <p>This simulation did not visit this step.</p>
      </section>
    );
  const before = trace.frames[visit - 1]?.state ?? view.definition.initial;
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
              to={flowPath(view.name, selected.id)}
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
  const { view, selected, trace, reload } = props;
  const { name, definition: flow } = view;
  const { graph, entity } = selected.step.node;
  const node = view.nodes[selected.id];
  const initial = Object.entries(flow.initial);
  const reused = Object.entries(flow.steps).filter(
    ([key, step]) =>
      key !== selected.id && step.node.graph === graph && step.node.entity === entity,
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
            to={flowPath(name)}
          >
            <Close />
          </IconButton>
        </header>
        <h2>{selected.id}</h2>
        {node ? (
          <Link className="definition" to={graphPath({ graph_name: graph }, node.id)}>
            <span>
              <b>{entity}</b> · {node.kind}
            </span>
            <span>
              Open in {graph} <Open />
            </span>
          </Link>
        ) : (
          <p className="stale">
            The node “{entity}” is unavailable in “{graph}”.
          </p>
        )}
        {reused.length > 0 && (
          <div className="repeats">
            <small>Other steps using this node</small>
            {reused.map(([key]) => (
              <Link to={flowPath(name, key)} key={key}>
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
