import ArrowForward from '@mui/icons-material/ArrowForward';
import Check from '@mui/icons-material/CheckCircleOutlined';
import ErrorOutline from '@mui/icons-material/ErrorOutlineOutlined';
import Button from '@mui/material/Button';

import { duration, type Entry, useLogs } from '@/_components/logs/entries';
import { Status } from '@/_components/status';
import { runLink } from '@/api/routes';
import { toolLabel } from '@/api/tools';

import { Events, Header, Panel } from './styles';

const activity = { target: 'activity' };
const time = new Intl.DateTimeFormat(undefined, { timeStyle: 'medium' });
const day = new Intl.DateTimeFormat(undefined, {
  month: 'short',
  day: 'numeric',
  hour: 'numeric',
  minute: '2-digit',
});

function timestamp(ms: number) {
  const date = new Date(ms);
  return (
    <time dateTime={date.toISOString()} title={date.toLocaleString()}>
      {(date.toDateString() === new Date().toDateString() ? time : day).format(date)}
    </time>
  );
}

function EventRow({ event }: { event: Entry }) {
  const { operation = event.target, origin, duration_ms, position, error_kind } = event.fields;
  const failed = event.level === 'error';
  const action = origin === 'cli' ? 'stopslop ' + operation : toolLabel(operation);
  return (
    <li data-error={failed}>
      {failed ? <ErrorOutline titleAccess="Failed" /> : <Check titleAccess="Succeeded" />}
      <div>
        <b title={operation}>{action}</b>
        {event.run_id && (
          <a href={runLink(Number(event.run_id))}>
            Run #{event.run_id}
            {position && ` · step ${position}`}
          </a>
        )}
        {error_kind && <strong>{error_kind.replaceAll('_', ' ')}</strong>}
      </div>
      <small>{origin?.toUpperCase()}</small>
      <span>{duration(duration_ms)}</span>
      {timestamp(event.at)}
    </li>
  );
}

export function Activity() {
  const { page, error, retry, pause } = useLogs(activity, 15);
  return (
    <Panel aria-labelledby="activity-log">
      <Header>
        <h2 id="activity-log">Activity</h2>
        <Button href="#/logs" endIcon={<ArrowForward />}>
          All logs
        </Button>
      </Header>
      {(!page || error) && <Status label="Loading activity…" error={error} retry={retry} />}
      {page &&
        (page.rows.length ? (
          <Events
            onScroll={(event) => {
              pause(event.currentTarget.scrollTop > 0);
            }}
          >
            {page.rows.map((event) => (
              <EventRow key={event.id} event={event} />
            ))}
          </Events>
        ) : (
          <p>No activity yet.</p>
        ))}
    </Panel>
  );
}
