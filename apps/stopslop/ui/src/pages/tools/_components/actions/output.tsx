import Alert from '@mui/material/Alert';
import TextField from '@mui/material/TextField';
import { useState } from 'react';

import { MarkdownPreview } from '@/_components/markdown';
import { isSearchResults, Results } from '@/_components/search';
import {
  type CatalogResults,
  catalogSearch,
  completedAssignments,
  type Document,
  finished,
  isCatalogResults,
  matchSummary,
  previousRunLabel,
  runAnnotationsLabel,
  taskInstructions,
} from '@/_components/studio/model';
import { Snapshot } from '@/_components/studio/runs';
import { catalogSave, type Schema } from '@/api/http';
import { annotationsLink, documentLink, runLink, workflowsLink } from '@/api/routes';

import { docsAppend } from './docs';
import { type Brief, catalogRead, type Entry, type Submit, workflowAction } from './model';
import * as S from './styles';
import { Archived } from './workflow';

function decode(text: string): unknown {
  try {
    return JSON.parse(text) as unknown;
  } catch {
    return text;
  }
}

function Listing({ entries, submit }: { entries: Entry[]; submit: Submit }) {
  const [query, search] = useState('');
  const matches = entries.filter((entry) =>
    [entry.id, entry.description, entry.kind]
      .join(' ')
      .toLowerCase()
      .includes(query.trim().toLowerCase()),
  );
  return (
    <>
      <TextField
        type="search"
        label="Filter definitions"
        value={query}
        onChange={(e) => {
          search(e.target.value);
        }}
      />
      <small>
        {matches.length} of {entries.length} definitions
      </small>
      <S.List>
        {matches.map((entry) => (
          <button
            key={entry.kind + '/' + entry.id}
            onClick={() => {
              submit({ kind: entry.kind, id: entry.id });
            }}
          >
            <small>{entry.kind}</small>
            <strong>{entry.id}</strong>
            <p>{entry.description}</p>
          </button>
        ))}
      </S.List>
    </>
  );
}

const editors = {
  skill: '#/skills/',
  task: workflowsLink + '/tasks/',
  workflow: workflowsLink + '/',
};

function Matches({ results }: { results: CatalogResults }) {
  return (
    <>
      <small role="status">{matchSummary(results)}</small>
      <S.List>
        {results.matches.map(({ kind, id, description, excerpt, skills }) => (
          <S.Row key={kind + '/' + id}>
            <S.Links>
              <strong>{id}</strong>
              <a href={editors[kind] + id} aria-label={`Open ${kind} ${id}`}>
                Open {kind}
              </a>
            </S.Links>
            <p>{description}</p>
            {excerpt && excerpt !== description && <p>{excerpt}</p>}
            {!!skills?.length && <p>Skills · {skills.join(', ')}</p>}
          </S.Row>
        ))}
      </S.List>
    </>
  );
}

function ResultDocument({ id }: { id?: string }) {
  return id ? <a href={documentLink(id)}>Open in Docs</a> : null;
}

type RunBrief = Brief & Schema['RunLinks'] & { parallel?: Schema['Instruction'][] };

// Parallel work can finish out of order. An archived run has no current item
// even when its checklist contains unfinished work.
function Progress({ brief }: { brief: RunBrief }) {
  const count = brief.checklist.filter(finished).length;
  const total = brief.checklist.length;
  const assignments = brief.current
    ? [{ item: brief.current, action: brief.action }, ...(brief.parallel ?? [])]
    : [];
  return (
    <>
      <S.Links>
        <a href={runLink(brief.run)}>
          #{brief.run} · {brief.name} · {brief.mode}
        </a>
        <ResultDocument id={brief.document_id} />
        {brief.previous_run && (
          <a href={runLink(brief.previous_run)}>
            {previousRunLabel}
            {brief.previous_run}
          </a>
        )}
        <a href={annotationsLink(brief.run)}>{runAnnotationsLabel}</a>
        <small>
          {count}/{total} finished
        </small>
      </S.Links>
      <progress aria-label={completedAssignments} max={total || 1} value={total ? count : 1} />
      <p>{brief.request}</p>
      {brief.superseded_by !== undefined ? (
        <Archived id={brief.superseded_by} />
      ) : (
        !brief.current && <Alert severity="success">{brief.action}</Alert>
      )}
      {assignments.map(({ item, action }) => (
        <details key={item.position} open={item === brief.current || item.status === 'blocked'}>
          <summary>
            {item.position} · {item.stage} / {item.task.id} · {item.status}
          </summary>
          <Alert severity="info">{action}</Alert>
          <Snapshot item={item} />
        </details>
      ))}
      <details>
        <summary>Run history</summary>
        {brief.checklist.map((row) => (
          <S.Row key={row.position}>
            {row.position} · {row.task} · {row.status}
            <p>{row.note}</p>
          </S.Row>
        ))}
      </details>
    </>
  );
}

function TextResult({ text }: { text: string }) {
  const [query, search] = useState('');
  const filtered = query
    ? text
        .split('\n')
        .filter((line) => line.toLowerCase().includes(query.toLowerCase()))
        .join('\n')
    : text;
  return (
    <>
      {text.length > 500 && (
        <TextField
          label="Find in output"
          type="search"
          value={query}
          onChange={(e) => {
            search(e.target.value);
          }}
        />
      )}
      <S.Source>{filtered || (text ? 'No lines match this filter' : 'Empty result')}</S.Source>
    </>
  );
}

function Definition({ item, saved }: { item: Document; saved: boolean }) {
  const kind = 'body' in item ? 'skill' : 'steps' in item ? 'workflow' : 'task';
  return (
    <>
      <S.Links>
        <strong role="status">
          {saved && 'Saved · '}
          {item.id}
        </strong>
        <a href={editors[kind] + item.id}>Open {kind}</a>
      </S.Links>
      {'body' in item ? <MarkdownPreview value={item.body} /> : <p>{item.description}</p>}
      {'steps' in item &&
        item.steps.map((step, i) => (
          <details key={i} open>
            <summary>
              {i + 1} · {step.name}
              {step.parallel && ' · Parallel tasks'}
            </summary>
            <ol>
              {step.tasks.map((task, j) => (
                <li key={j}>
                  <a href={editors.task + task}>{task}</a>
                </li>
              ))}
            </ol>
          </details>
        ))}
      {'goal' in item && (
        <>
          <MarkdownPreview value={taskInstructions(item)} />
          <p>
            <b>Skills</b> {item.skills.join(', ') || 'None'}
          </p>
          <p>{item.delegate ? 'Delegate this task' : 'Handle directly'}</p>
        </>
      )}
      <details>
        <summary>Definition JSON</summary>
        <TextResult text={JSON.stringify(item, null, 2)} />
      </details>
    </>
  );
}

function object(data: unknown): data is Record<string, unknown> {
  return !!data && typeof data === 'object' && !Array.isArray(data);
}

function catalogResult(name: string, data: unknown, submit: Submit) {
  if (name === catalogSearch && isCatalogResults(data)) return <Matches results={data} />;
  if (name !== catalogRead && name !== catalogSave) return;
  if (Array.isArray(data)) return <Listing entries={data as Entry[]} submit={submit} />;
  if (object(data) && typeof data.id === 'string')
    return <Definition item={data as Document} saved={name === catalogSave} />;
}

function Appended({ id, result }: { id: string; result: Record<string, unknown> }) {
  const { workflow_id: run, position, body } = result;
  return (
    <>
      <S.Links>
        <strong role="status">
          {typeof run === 'number' && typeof position === 'number' ? (
            <a href={runLink(run)}>
              Run #{run} · Task {position} done
            </a>
          ) : (
            'Appended to ' + id
          )}
        </strong>
        <ResultDocument id={id} />
      </S.Links>
      {typeof body === 'string' && <MarkdownPreview value={body} />}
      <details>
        <summary>Full response</summary>
        <TextResult text={JSON.stringify(result, null, 2)} />
      </details>
    </>
  );
}

export function Output({ name, result, submit }: { name: string; result: string; submit: Submit }) {
  const data = decode(result);
  if (isSearchResults(name, data)) return <Results results={data} />;
  const catalog = catalogResult(name, data, submit);
  if (catalog) return catalog;
  if (!object(data))
    return <TextResult text={typeof data === 'string' ? data : JSON.stringify(data, null, 2)} />;
  if (Array.isArray(data.checklist)) {
    return (
      <>
        <Progress brief={data as RunBrief} />
        <details>
          <summary>Full response</summary>
          <TextResult text={JSON.stringify(data, null, 2)} />
        </details>
      </>
    );
  }
  if (workflowAction(name) === 'apply' && data.locked === true)
    return (
      <Alert severity="success">
        Specification locked. Verify coverage before marking the task done.
      </Alert>
    );
  if (name === docsAppend && typeof data.id === 'string')
    return <Appended id={data.id} result={data} />;
  return <TextResult text={JSON.stringify(data, null, 2)} />;
}
