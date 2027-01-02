import Button from '@mui/material/Button';
import TextField from '@mui/material/TextField';
import { useState } from 'react';

import { MarkdownPreview } from '@/_components/markdown';
import { isSearchResults, Results } from '@/_components/search';
import { MarkdownResult } from '@/_components/studio/instructions';
import {
  type Assignment,
  type Brief,
  type CatalogEntry,
  type CatalogResults,
  catalogSearch,
  type Document,
  isCatalogResults,
  isTask,
  matchSummary,
  type Run,
  skillTags,
  taskInstructions,
} from '@/_components/studio/model';
import { outputLabel, outputList } from '@/_components/studio/task';
import { taskId } from '@/_components/studio/workflow';
import { catalogSave, type WorkflowPage } from '@/api/http';
import { documentLink, runLink, workflowsLink } from '@/api/routes';
import { completedStages, workflowTools } from '@/api/tools';

import { docsAppend } from './docs';
import { catalogRead, isWorkflow, type Submit } from './model';
import * as S from './styles';

function decode(text: string): unknown {
  try {
    return JSON.parse(text) as unknown;
  } catch {
    return text;
  }
}

function Tags({ tags }: { tags?: string[] }) {
  return tags?.length ? <p>Tags · {tags.join(', ')}</p> : null;
}

function Listing({ entries, submit }: { entries: CatalogEntry[]; submit: Submit }) {
  const [query, search] = useState('');
  const matches = entries.filter((entry) =>
    [entry.id, entry.title, entry.description, entry.kind, entry.tags?.join(' ')]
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
            <strong>{entry.title ? entry.title + ' · ' + entry.id : entry.id}</strong>
            {entry.description !== entry.title && <p>{entry.description}</p>}
            <Tags tags={entry.tags} />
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
        {results.matches.map(({ kind, id, title, description, excerpt, skills, tags }) => (
          <S.Row key={kind + '/' + id}>
            <S.Links>
              <strong>{title ? title + ' · ' + id : id}</strong>
              <a href={editors[kind] + id} aria-label={`Open ${kind} ${id}`}>
                Open {kind}
              </a>
            </S.Links>
            {description !== title && <p>{description}</p>}
            {excerpt && excerpt !== description && excerpt !== tags?.join(' ') && <p>{excerpt}</p>}
            <Tags tags={tags} />
            {!!skills?.length && <p>Skills · {skills.join(', ')}</p>}
          </S.Row>
        ))}
      </S.List>
    </>
  );
}

function RunResult({ run }: { run: Run }) {
  const count = run.stages.filter((stage) => stage.status === 'complete').length;
  return (
    <>
      <S.Links>
        <a href={runLink(run.id)}>
          Open run #{run.id} · {run.name}
        </a>
        <strong role="status">
          {run.status} · {run.mode}
        </strong>
      </S.Links>
      <p>{run.request}</p>
      <small>
        {count}/{run.stages.length} stages complete
      </small>
      <progress aria-label={completedStages} max={run.stages.length || 1} value={count} />
      {run.stages.map((stage) => (
        <details key={stage.position} open={stage.status === 'active'}>
          <summary>
            {stage.position}. {stage.name} · {stage.status}
          </summary>
          {stage.assignments.map((item) => (
            <AssignmentResult key={item.id} item={item} />
          ))}
        </details>
      ))}
      <a href={runLink(run.id)}>Review assignments, approvals and final changes</a>
    </>
  );
}

function AssignmentResult({ item }: { item: Assignment }) {
  return (
    <S.Row>
      <strong>
        {item.name} · {item.status}
      </strong>
      <p>
        Assignment <code>{item.id}</code>
        {item.agent && ' · ' + item.agent}
      </p>
      {item.tasks.map((task) => {
        const attempt = task.attempts.at(-1);
        return (
          <div key={task.position}>
            {task.position}. {task.alias} · {attempt?.verdict ?? 'pending'}
            {attempt?.outputs.map((output) => (
              <p key={output.id}>
                {output.name} · {outputLabel(output.kind)} · Output #{output.id}
              </p>
            ))}
          </div>
        );
      })}
    </S.Row>
  );
}

function BriefResult({ brief }: { brief: Brief }) {
  return (
    <>
      <S.Links>
        <a href={runLink(brief.run)}>
          Run #{brief.run} · {brief.stage}
        </a>
        <strong>Assignment {brief.assignment}</strong>
      </S.Links>
      <p>{brief.objective}</p>
      <strong>
        {brief.position}. {brief.task.id} · {brief.task.description}
      </strong>
      <MarkdownPreview value={brief.instruction} />
      {brief.approval && <a href={runLink(brief.run)}>Review proposal in the run</a>}
      {brief.worktree && (
        <S.Links>
          <code>{brief.worktree}</code>
          <a href={'#/tools/code_search?assignment=' + encodeURIComponent(brief.assignment)}>
            Search this checkout
          </a>
        </S.Links>
      )}
      {!!brief.scope.length && <p>Scope · {brief.scope.join(', ')}</p>}
      {!!brief.conflicts.length && <p>Conflicts · {brief.conflicts.join(', ')}</p>}
      {Object.entries(brief.inputs).map(([label, output]) => (
        <p key={label}>
          {label} · Output #{output.id} · {output.size} bytes
        </p>
      ))}
      <details>
        <summary>Request and task instructions</summary>
        <p>{brief.request}</p>
        <MarkdownPreview value={taskInstructions(brief.task)} />
      </details>
      <details>
        <summary>Expected outputs</summary>
        <MarkdownPreview value={outputList(brief.task.outputs)} />
        {Object.entries(brief.task.outputs).map(([name, output]) =>
          output.type === 'data' ? (
            <details key={name}>
              <summary>{name} · JSON schema</summary>
              <TextResult text={JSON.stringify(output.schema, null, 2)} />
            </details>
          ) : null,
        )}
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
  const kind = 'body' in item ? 'skill' : 'stages' in item ? 'workflow' : 'task';
  return (
    <>
      <S.Links>
        <strong role="status">
          {saved && 'Saved · '}
          {item.id}
        </strong>
        <a href={editors[kind] + item.id}>Open {kind}</a>
      </S.Links>
      <Tags tags={skillTags(item)} />
      {'body' in item ? <MarkdownPreview value={item.body} /> : <p>{item.description}</p>}
      {'stages' in item &&
        item.stages.map((stage, i) => (
          <details key={i} open>
            <summary>
              {i + 1} · {stage.title ?? stage.name}
              {stage.groups.length > 1 && ' · ' + (stage.consolidation ?? 'combine')}
            </summary>
            {stage.groups.map((group) => (
              <S.Row key={group.name}>
                <strong>{group.name}</strong>
                <p>{group.objective}</p>
                <ol>
                  {group.tasks.map((task, j) => (
                    <li key={j}>
                      <a href={editors.task + taskId(task)}>{taskId(task)}</a>
                      {typeof task !== 'string' && ' as ' + task.as}
                    </li>
                  ))}
                </ol>
              </S.Row>
            ))}
          </details>
        ))}
      {isTask(item) && (
        <>
          <MarkdownPreview value={taskInstructions(item)} />
          <p>
            <b>Skills</b> {item.skills.join(', ') || 'None'}
          </p>
          <strong>Outputs</strong>
          <MarkdownPreview value={outputList(item.outputs)} />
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
  if (Array.isArray(data)) return <Listing entries={data as CatalogEntry[]} submit={submit} />;
  if (object(data) && typeof data.id === 'string')
    return <Definition item={data as Document} saved={name === catalogSave} />;
}

function Appended({ id, result }: { id: string; result: Record<string, unknown> }) {
  const { body } = result;
  return (
    <>
      <S.Links>
        <strong role="status">Appended to {id}</strong>
        <a href={documentLink(id)}>Open in Docs</a>
      </S.Links>
      {typeof body === 'string' && <MarkdownPreview value={body} />}
      <details>
        <summary>Full response</summary>
        <TextResult text={JSON.stringify(result, null, 2)} />
      </details>
    </>
  );
}

type Props = { name: string; result: string; args: Record<string, unknown>; submit: Submit };

function isWorkflowPage(data: Record<string, unknown>): data is WorkflowPage {
  return (
    typeof data.text === 'string' &&
    (data.next == null || typeof data.next === 'number') &&
    (data.kind === undefined || typeof data.kind === 'string')
  );
}

function WorkflowResult({
  name,
  data,
  args,
  submit,
}: Omit<Props, 'result'> & { data: Record<string, unknown> }) {
  if (isWorkflowPage(data)) {
    const { text, next, kind } = data;
    const offset = typeof args.offset === 'number' ? args.offset : 0;
    if (name === workflowTools.output && kind === 'text' && offset === 0 && next == null)
      return <MarkdownResult text={text} />;
    return (
      <>
        <small>Byte offset {offset}</small>
        <TextResult text={text} />
        {next != null && (
          <Button
            onClick={() => {
              submit({ ...args, offset: next });
            }}
          >
            Next page · Byte {next}
          </Button>
        )}
      </>
    );
  }
  return (
    <>
      {Array.isArray(data.stages) && <RunResult run={data as Run} />}
      {typeof data.assignment === 'string' && data.task != null && (
        <BriefResult brief={data as Brief} />
      )}
      <details>
        <summary>Full response</summary>
        <TextResult text={JSON.stringify(data, null, 2)} />
      </details>
    </>
  );
}

export function Output({ name, result, submit, args }: Props) {
  const data = decode(result);
  if (!isWorkflow(name) && (args.assignment || args.directory)) {
    return <TextResult text={typeof data === 'string' ? data : JSON.stringify(data, null, 2)} />;
  }
  if (isSearchResults(name, data)) return <Results results={data} />;
  const catalog = catalogResult(name, data, submit);
  if (catalog) return catalog;
  if (object(data)) {
    if (isWorkflow(name)) return <WorkflowResult {...{ name, data, args, submit }} />;
    if (name === docsAppend && typeof data.id === 'string')
      return <Appended id={data.id} result={data} />;
  }
  return <TextResult text={typeof data === 'string' ? data : JSON.stringify(data, null, 2)} />;
}
