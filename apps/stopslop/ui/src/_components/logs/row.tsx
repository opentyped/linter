import ExpandMore from '@mui/icons-material/ExpandMore';
import { useState } from 'react';

import { duration, type Entry } from './entries';
import type { Apply } from './filters';

const stamp = new Intl.DateTimeFormat(undefined, {
  month: 'short',
  day: 'numeric',
  hourCycle: 'h23',
  hour: '2-digit',
  minute: '2-digit',
  second: '2-digit',
  fractionalSecondDigits: 3,
});

function summary({ fields, message, target }: Entry) {
  const { origin, operation, error_kind, duration_ms } = fields;
  const action = [origin?.toUpperCase(), operation].filter(Boolean).join(' ');
  return [action, message, error_kind, duration(duration_ms)].filter(Boolean).join(' · ') || target;
}

export function LogRow({ entry, add }: { entry: Entry; add: Apply }) {
  const [open, toggle] = useState(false);
  const { at, level, target, run_id, assignment_id } = entry;
  const date = new Date(at);
  return (
    <>
      <tr>
        <td>
          <time dateTime={date.toISOString()} title={date.toLocaleString()}>
            {stamp.format(date)}
          </time>
        </td>
        <td>
          <button
            data-level={level}
            onClick={() => {
              add({ level });
            }}
          >
            {level}
          </button>
        </td>
        <td>
          <button
            onClick={() => {
              add({ target });
            }}
          >
            {target}
          </button>
        </td>
        <td>
          {run_id && (
            <button
              onClick={() => {
                add({ run: run_id });
              }}
            >
              Run {run_id}
            </button>
          )}
          {assignment_id && (
            <button
              onClick={() => {
                add({ assignment: assignment_id });
              }}
            >
              Assignment {assignment_id}
            </button>
          )}
        </td>
        <td>
          <button
            className="summary"
            aria-expanded={open}
            onClick={() => {
              toggle(!open);
            }}
          >
            {summary(entry)}
            <ExpandMore fontSize="small" />
          </button>
        </td>
      </tr>
      {open && <Details entry={entry} add={add} />}
    </>
  );
}

function Details({ entry, add }: { entry: Entry; add: Apply }) {
  return (
    <tr>
      <td colSpan={5} className="fields">
        <code>#{entry.id}</code>
        {Object.entries(entry.fields).map(([key, value]) => {
          const field = key + '=' + value;
          return (
            <button
              key={key}
              onClick={() => {
                add({ field });
              }}
            >
              {field}
            </button>
          );
        })}
      </td>
    </tr>
  );
}
