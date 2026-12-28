import Alert from '@mui/material/Alert';
import TextField from '@mui/material/TextField';
import { useState } from 'react';

import { MarkdownPreview } from '@/_components/markdown';
import {
  completedAssignments,
  type Document,
  runAnnotationsLabel,
} from '@/_components/studio/model';
import { annotationsLink } from '@/api/routes';

import { type Brief, catalogRead, type Entry, type Submit, workflowAction } from './model';
import * as S from './styles';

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

function Progress({ brief }: { brief: Brief }) {
  const item = brief.current;
  const count = brief.checklist.length;
  const finished = item ? item.position - 1 : count;
  return (
    <>
      <S.Links>
        <strong>
          #{brief.run} · {brief.name} · {brief.mode}
        </strong>
        <a href={annotationsLink(brief.run)}>{runAnnotationsLabel}</a>
        <small>
          {finished}/{count} finished
        </small>
      </S.Links>
      <progress aria-label={completedAssignments} max={count || 1} value={count ? finished : 1} />
      <p>{brief.request}</p>
      <Alert severity={item ? 'info' : 'success'}>{brief.action}</Alert>
      {item && (
        <>
          <strong>
            {item.position} · {item.stage} / {item.task.id} · {item.status}
          </strong>
          <p>{item.task.description}</p>
          <p>
            <b>When</b> {item.task.when}
          </p>
          <p>
            <b>Goal</b> {item.task.goal}
          </p>
          <p>
            <b>Done when</b> {item.task.done}
          </p>
          {item.lessons.map((skill) => (
            <details key={skill.id}>
              <summary>{skill.id}</summary>
              <MarkdownPreview value={skill.body} />
            </details>
          ))}
        </>
      )}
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

function Definition({ item }: { item: Document }) {
  return (
    <>
      <strong>{item.id}</strong>
      {'body' in item ? <MarkdownPreview value={item.body} /> : <p>{item.description}</p>}
      {'steps' in item &&
        item.steps.map((step, i) => (
          <details key={i} open>
            <summary>
              {i + 1} · {step.name}
            </summary>
            <ol>
              {step.tasks.map((task, j) => (
                <li key={j}>{task}</li>
              ))}
            </ol>
          </details>
        ))}
      {'goal' in item && (
        <>
          <p>
            <b>When</b> {item.when}
          </p>
          <p>
            <b>Goal</b> {item.goal}
          </p>
          <p>
            <b>Done when</b> {item.done}
          </p>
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

export function Output({ name, result, submit }: { name: string; result: string; submit: Submit }) {
  const data = decode(result);
  if (name === catalogRead && Array.isArray(data))
    return <Listing entries={data as Entry[]} submit={submit} />;
  if (!object(data))
    return <TextResult text={typeof data === 'string' ? data : JSON.stringify(data, null, 2)} />;
  if (name === catalogRead && typeof data.id === 'string')
    return <Definition item={data as Document} />;
  if (Array.isArray(data.checklist)) {
    return (
      <>
        <Progress brief={data as Brief} />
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
  return <TextResult text={JSON.stringify(data, null, 2)} />;
}
