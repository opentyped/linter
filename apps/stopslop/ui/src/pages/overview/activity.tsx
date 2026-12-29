import Check from '@mui/icons-material/CheckCircleOutlined';
import ErrorOutline from '@mui/icons-material/ErrorOutlineOutlined';
import Button from '@mui/material/Button';
import { useEffect, useState } from 'react';

import { Status } from '@/_components/status';
import { listLogs, type Schema } from '@/api/http';
import { runLink } from '@/api/routes';
import { toolLabel } from '@/api/tools';
import { loadError, type Resource } from '@/store/app';

import { Events, Header, Panel } from './styles';

type Entry = Schema['Activity'];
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
  const { operation, duration_ms, workflow_id, position, error_kind } = event;
  const action = event.origin === 'cli' ? 'stopslop ' + operation : toolLabel(operation);
  return (
    <li data-error={!!error_kind}>
      {error_kind ? <ErrorOutline titleAccess="Failed" /> : <Check titleAccess="Succeeded" />}
      <div>
        <b title={operation}>{action}</b>
        {workflow_id && (
          <a href={runLink(workflow_id)}>
            Run #{workflow_id}
            {position && ` · step ${position}`}
          </a>
        )}
        {error_kind && <strong>{error_kind.replaceAll('_', ' ')}</strong>}
      </div>
      <small>{event.origin.toUpperCase()}</small>
      <span>
        {duration_ms >= 1000 ? (duration_ms / 1000).toFixed(1) + ' s' : `${duration_ms} ms`}
      </span>
      {timestamp(event.timestamp_ms)}
    </li>
  );
}

// A run can advance through another local client. Refresh only the visible, newest page.
function useEvents(before?: number) {
  const [version, retry] = useState(0);
  const [state, set] = useState<Resource<Entry[]> & { before?: number }>();
  useEffect(() => {
    const controller = new AbortController();
    const { signal } = controller;
    let timer: number | undefined;
    let busy = false;

    function refresh() {
      if (!busy && !document.hidden && !signal.aborted) void read();
    }

    async function read() {
      window.clearTimeout(timer);
      busy = true;
      try {
        const data = await listLogs(signal, before);
        if (!signal.aborted) {
          set({ before, data });
          if (!before) timer = window.setTimeout(refresh, 5000);
        }
      } catch (error) {
        if (!signal.aborted) set({ before, error: loadError(error) });
      } finally {
        busy = false;
      }
    }

    refresh();
    document.addEventListener('visibilitychange', refresh);
    return () => {
      controller.abort();
      window.clearTimeout(timer);
      document.removeEventListener('visibilitychange', refresh);
    };
  }, [before, version]);
  return {
    ...(state?.before === before ? state : {}),
    retry: () => {
      retry((n) => n + 1);
    },
  };
}

export function Activity() {
  const [cursors, visit] = useState<number[]>([]);
  const { data, error, retry } = useEvents(cursors.at(-1));
  const last = data?.at(-1)?.id;
  return (
    <Panel aria-labelledby="activity-log">
      <Header>
        <h2 id="activity-log">Activity</h2>
        <div>
          {cursors.length > 0 && (
            <Button
              onClick={() => {
                visit(cursors.slice(0, -1));
              }}
            >
              Newer
            </Button>
          )}
          {last && data.length === 50 && (
            <Button
              onClick={() => {
                visit([...cursors, last]);
              }}
            >
              Older
            </Button>
          )}
        </div>
      </Header>
      {!data ? (
        <Status label="Loading activity…" error={error} retry={retry} />
      ) : data.length ? (
        <Events key={cursors.at(-1) ?? 0}>
          {data.map((event) => (
            <EventRow key={event.id} event={event} />
          ))}
        </Events>
      ) : (
        <p>{cursors.length ? 'No earlier activity.' : 'No activity yet.'}</p>
      )}
    </Panel>
  );
}
