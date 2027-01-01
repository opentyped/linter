import Button from '@mui/material/Button';
import MenuItem from '@mui/material/MenuItem';
import TextField from '@mui/material/TextField';
import { type ReactNode, useState } from 'react';

import { linkedRun, reviewLabel } from '@/_components/library';
import { progress } from '@/_components/loading';
import { trimWhitespace } from '@/_components/markdown/whitespace';
import { PathInput } from '@/_components/path';
import { toolIssue, toolPaths } from '@/_components/path/model';
import { Status } from '@/_components/status';
import { useRead } from '@/_components/studio/history';
import { catalogSearch, searchByIntent } from '@/_components/studio/model';
import { listRuns } from '@/api/http';
import { checkTool, rulesTool, showDependencies, toolLabel } from '@/api/tools';

import type { Controls, FormProps } from './model';
import { RunSelect } from './run-select';
import * as S from './styles';

const scopes = {
  arch_overview: [
    'Path',
    'Enter an existing or proposed file. Leave blank for the project architecture.',
    'View architecture',
  ],
  [rulesTool]: [
    'Rule names',
    'One name per line or separated by commas. Leave blank for all rules.',
    'Show rules',
  ],
  arch_dependencies: [
    'Path',
    'Optional file or directory. Shows dependencies in both directions and order violations.',
    showDependencies,
  ],
  [checkTool]: [
    'Project paths',
    'One path per line. Leave blank to check the whole project.',
    'Check project',
  ],
} as const;

export function isInspection(name: string): name is keyof typeof scopes {
  return Object.hasOwn(scopes, name);
}

export function Inspect({
  name,
  submit,
  assignment,
}: FormProps & { name: keyof typeof scopes; assignment?: string }) {
  const [value, set] = useState('');
  const [label, helperText, action] = scopes[name];
  const rules = name === rulesTool;
  const multiple = name === checkTool;
  const entries = toolPaths(value, rules);
  const issue = rules ? undefined : toolIssue(entries, 'either');

  function run() {
    if (issue) return;
    if (!entries.length) submit({});
    else if (rules) submit({ names: entries });
    else if (multiple) submit({ paths: entries });
    else submit({ path: entries[0] });
  }

  return (
    <>
      {rules || assignment ? (
        <TextField
          {...{ label, value }}
          error={!!issue}
          helperText={issue ?? helperText}
          multiline={rules || multiple}
          minRows={rules || multiple ? 3 : undefined}
          onChange={(e) => {
            set(e.target.value);
          }}
        />
      ) : (
        <PathInput
          {...{ label, helperText, value, issue, multiple }}
          kind="either"
          onChange={set}
        />
      )}
      <Button variant="contained" disabled={!!issue} onClick={run}>
        {action}
      </Button>
    </>
  );
}

function searchIssue(query: string) {
  if (Array.from(query).length > 1024) return 'Use up to 1,024 characters.';
  if (!/[\p{Alphabetic}\p{Number}]/u.test(query)) return 'Include at least one word or number.';
}

type SearchProps = {
  name: string;
  clear: () => void;
  onSearch: (query: string) => void;
  queryOptional?: boolean;
  children: ReactNode;
};

export function SearchForm({ name, clear, onSearch, queryOptional, children }: SearchProps) {
  const [text, set] = useState('');
  const query = trimWhitespace(text);
  const issue = !query && queryOptional ? undefined : searchIssue(query);

  function search() {
    if (!issue) onSearch(query);
  }

  return (
    <S.Form
      onSubmit={(event) => {
        event.preventDefault();
        search();
      }}
    >
      <TextField
        type="search"
        label={searchByIntent}
        placeholder={
          name === catalogSearch ? 'Describe what you want to do' : 'Words or a question'
        }
        value={text}
        required={!queryOptional}
        error={!!text && !!issue}
        helperText={text && issue}
        onChange={(event) => {
          clear();
          set(event.target.value);
        }}
        onKeyDown={(event) => {
          if (event.key !== 'Enter' || event.nativeEvent.isComposing) return;
          event.preventDefault();
          search();
        }}
      />
      {children}
      <Button type="submit" variant="contained" disabled={!!issue}>
        {toolLabel(name)}
      </Button>
    </S.Form>
  );
}

export function LibrarySearch({ name, clear, submit }: Controls & { name: string }) {
  const [status, setStatus] = useState('all');
  const [id, select] = useState<number>();
  const [attempt, retry] = useState(0);
  const runs = useRead(listRuns, attempt);

  function search(query: string) {
    submit({
      query,
      ...(status !== 'all' && { stale: status === 'stale' }),
      ...(id !== undefined && { workflow_id: id }),
    });
  }

  return (
    <SearchForm name={name} clear={clear} onSearch={search}>
      <TextField
        select
        label="Review status"
        value={status}
        onChange={(event) => {
          clear();
          setStatus(event.target.value);
        }}
      >
        <MenuItem value="all">All</MenuItem>
        <MenuItem value="current">Current</MenuItem>
        <MenuItem value="stale">{reviewLabel}</MenuItem>
      </TextField>
      {runs.data ? (
        <RunSelect
          runs={runs.data.filter((run) => Number.isSafeInteger(run.id) && run.id > 0)}
          id={id}
          label={linkedRun}
          empty="All runs"
          select={(next) => {
            clear();
            select(next);
          }}
        />
      ) : (
        <Status
          label={progress.runs}
          error={runs.error}
          retry={() => {
            retry((n) => n + 1);
          }}
        />
      )}
    </SearchForm>
  );
}
