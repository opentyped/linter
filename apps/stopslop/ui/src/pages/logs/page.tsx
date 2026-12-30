import Button from '@mui/material/Button';
import { useState } from 'react';
import { useSearchParams } from 'react-router';

import { type Filters, type Query, useLogs } from '@/_components/logs/entries';
import { type Apply, FilterBar, filtersOf } from '@/_components/logs/filters';
import { LogRow } from '@/_components/logs/row';
import { Status } from '@/_components/status';

import { Board, Grid, Tools } from './styles';

export function Logs() {
  const [search, setSearch] = useSearchParams();
  const filters = filtersOf(search);
  return (
    <Board aria-label="Project logs">
      <Results key={search.toString()} filters={filters} apply={setSearch} />
    </Board>
  );
}

function Results({ filters, apply }: { filters: Filters; apply: Apply }) {
  const [query, visit] = useState<Query>(filters);
  return (
    <>
      <FilterBar filters={filters} apply={apply} />
      <View
        key={JSON.stringify(query)}
        query={query}
        visit={(cursor) => {
          visit({ ...filters, ...cursor });
        }}
        add={(filter) => {
          apply({ ...filters, ...filter });
        }}
      />
    </>
  );
}

type Props = { query: Query; visit: (cursor: Query) => void; add: Apply };

function View({ query, visit, add }: Props) {
  const { page, error, retry, pause } = useLogs(query, 50);
  const [away, setAway] = useState(false);
  const live = query.before === undefined && query.after === undefined;
  const status = error ? 'Offline' : !page ? 'Loading' : away ? 'Paused' : 'Live';
  return (
    <>
      <Toolbar page={page} live={live} visit={visit} status={status} />
      {(!page || error) && <Status label="Loading logs…" error={error} retry={retry} />}
      {page &&
        (page.rows.length ? (
          <Grid
            onScroll={(event) => {
              const down = event.currentTarget.scrollTop > 3;
              pause(down);
              setAway(down);
            }}
          >
            <table aria-label="Log entries">
              <thead>
                <tr>
                  <th>Time</th>
                  <th>Level</th>
                  <th>Target</th>
                  <th>Run / assignment</th>
                  <th>Summary</th>
                </tr>
              </thead>
              <tbody>
                {page.rows.map((entry) => (
                  <LogRow key={entry.id} entry={entry} add={add} />
                ))}
              </tbody>
            </table>
          </Grid>
        ) : (
          <p>{Object.keys(query).length ? 'No matching log entries.' : 'No log entries yet.'}</p>
        ))}
    </>
  );
}

type ToolbarProps = {
  page: ReturnType<typeof useLogs>['page'];
  live: boolean;
  status: string;
  visit: Props['visit'];
};

function Toolbar({ page, live, status, visit }: ToolbarProps) {
  const first = page?.rows[0]?.id;
  const last = page?.rows.at(-1)?.id;
  return (
    <Tools>
      <h2>Logs</h2>
      {live ? (
        <span data-live={status === 'Live'}>{status}</span>
      ) : (
        <Button
          onClick={() => {
            visit({});
          }}
        >
          Latest
        </Button>
      )}
      <Button
        disabled={!page?.newer || !first}
        onClick={() => {
          visit({ after: first });
        }}
      >
        Newer
      </Button>
      <Button
        disabled={!page?.older || !last}
        onClick={() => {
          visit({ before: last });
        }}
      >
        Older
      </Button>
    </Tools>
  );
}

export default Logs;
