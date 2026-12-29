import Alert from '@mui/material/Alert';
import Button from '@mui/material/Button';
import TextField from '@mui/material/TextField';
import { type RefObject, useLayoutEffect, useMemo, useRef, useState } from 'react';

import { firmLabel, useRecheck } from '@/_components/finding';
import { progress } from '@/_components/loading';
import {
  type Issue,
  issueEntries,
  IssueList,
  issueSource,
  issueTitle,
  type Reports,
} from '@/_components/report';
import { Status, unavailable } from '@/_components/status';
import { useReplace, useRoute } from '@/route';

import { Details } from './details';
import { Browser, Screen, Toolbar } from './styles';

const pageSize = 100;
type Props = Reports & { skipped: string[]; retry: () => void };

function matches(entry: Issue, query: string) {
  const { problem, paths } = entry;
  const { path, message, rule, hint, document } = problem;
  const fields = [path, message, rule, hint, document, issueSource(entry), issueTitle(entry)];
  return (
    fields.some((field) => field?.toLowerCase().includes(query)) ||
    paths?.some((file) => file.toLowerCase().includes(query))
  );
}

// A history traversal can open or close the inspector without a click.
function useIssueFocus(page: RefObject<HTMLDivElement | null>, id?: string) {
  const trigger = useRef<HTMLAnchorElement | null>(null);
  useLayoutEffect(() => {
    if (id) {
      trigger.current = page.current?.querySelector<HTMLAnchorElement>('a[aria-current]') ?? null;
      page.current?.querySelector('aside')?.focus({ preventScroll: true });
    } else if (document.activeElement === document.body) {
      trigger.current?.focus();
    }
  }, [page, id]);
}

type SearchProps = {
  query: string;
  filter: (value: string) => void;
  skipped: string[];
  count?: number;
  total?: number;
  recheck: () => void;
};

function Search({ query, filter, skipped, count, total, recheck }: SearchProps) {
  return (
    <Toolbar>
      <div>
        <h2>Issues</h2>
        {count !== undefined && (
          <span role="status" aria-label={`${count} ${count === 1 ? 'issue' : 'issues'}`}>
            {count.toLocaleString()}
            {total !== count && ' of ' + String(total)}
          </span>
        )}
      </div>
      <TextField
        label="Search issues"
        size="small"
        type="search"
        value={query}
        slotProps={{
          htmlInput: { 'aria-description': 'Search by rule, path, message, hint or document' },
        }}
        onChange={(event) => {
          filter(event.target.value);
        }}
      />
      {skipped.length > 0 && <small>Skipped checks that run programs · {skipped.join(', ')}</small>}
      <Button variant="outlined" disabled={count === undefined} onClick={recheck}>
        Recheck
      </Button>
    </Toolbar>
  );
}

function pageAt(index: number) {
  const start = Math.floor(Math.max(index, 0) / pageSize) * pageSize;
  return { start, end: start + pageSize };
}

// Direct links can point well past the first page. Keep their surrounding
// rows mounted when the inspector closes so keyboard focus can return there.
function Results({ rows, index }: { rows: Issue[]; index: number }) {
  const [{ start, end }, setRange] = useState(() => pageAt(index));
  if (index >= 0 && (index < start || index >= end)) setRange(pageAt(index));
  return (
    <>
      {start > 0 && (
        <Button
          onClick={() => {
            setRange({ start: start - pageSize, end });
          }}
        >
          Show earlier
        </Button>
      )}
      <IssueList
        entries={rows.slice(start, end)}
        detail={{ selected: rows[index]?.id, firmLabel }}
      />
      {rows.length > end && (
        <Button
          onClick={() => {
            setRange({ start, end: end + pageSize });
          }}
        >
          Show more
        </Button>
      )}
    </>
  );
}

function useIssues({ data }: Reports['problems']) {
  const { detail, session } = useRoute();
  const replace = useReplace();
  const [{ query, typed }, setSearch] = useState({ query: '', typed: session });
  const entries = useMemo(() => data && issueEntries(data), [data]);
  const term = query.trim().toLowerCase();
  const rows = term ? entries?.filter((entry) => matches(entry, term)) : entries;
  const index = rows?.findIndex((entry) => entry.id === detail) ?? -1;

  // Back can restore a link hidden by a more recent search.
  if (typed !== session && detail && term && index < 0) setSearch({ query: '', typed: session });

  function close() {
    replace('/issues');
  }

  function filter(value: string) {
    setSearch({ query: value, typed: session });
    if (detail) close();
  }

  return {
    term,
    rows,
    index,
    detail,
    selected: rows?.[index],
    close,
    search: { query, filter, count: rows?.length, total: entries?.length },
  };
}

export function Findings({ arch, problems, skipped, retry }: Props) {
  const { page, recheck } = useRecheck(retry);
  const { term, rows, index, detail, selected, close, search } = useIssues(problems);
  useIssueFocus(page, selected?.id);

  function refresh() {
    close();
    recheck();
  }

  return (
    <Screen
      ref={page}
      onKeyDown={(event) => {
        if (
          event.key === 'Escape' &&
          selected &&
          !(event.target instanceof Element && event.target.matches('input'))
        )
          close();
      }}
    >
      <Search {...search} skipped={skipped} recheck={refresh} />
      {!rows ? (
        <Status
          retry={problems.error !== undefined || arch.error !== undefined ? retry : undefined}
          label={progress.issues}
          error={problems.error ?? unavailable(arch)}
        />
      ) : (
        <Browser data-open={!!selected}>
          <div className="results">
            {detail && !selected && (
              <Alert severity="info" onClose={close}>
                This issue is no longer in the report.
              </Alert>
            )}
            {rows.length ? (
              <Results key={term} rows={rows} index={index} />
            ) : (
              <Empty filtered={!!term} partial={!!skipped.length} />
            )}
          </div>
          {selected && (
            <Details
              key={selected.id}
              entry={selected}
              spec={arch.data?.spec ?? ''}
              query={term}
              close={close}
              recheck={refresh}
            />
          )}
        </Browser>
      )}
    </Screen>
  );
}

function Empty({ filtered, partial }: { filtered: boolean; partial: boolean }) {
  if (filtered) return <p>No matching issues.</p>;
  return <p>{partial ? 'No issues in completed checks.' : 'No issues found.'}</p>;
}
