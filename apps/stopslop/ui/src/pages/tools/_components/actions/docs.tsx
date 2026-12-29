import { Alert, Autocomplete, Button, createFilterOptions, TextField } from '@mui/material';
import { useContext, useState } from 'react';

import { reviewLabel } from '@/_components/library';
import { progress } from '@/_components/loading';
import { Markdown } from '@/_components/markdown';
import { trimWhitespace } from '@/_components/markdown/whitespace';
import { Status } from '@/_components/status';
import { useRead } from '@/_components/studio/history';
import { current, type Run, runLink } from '@/_components/studio/model';
import { CatalogLabel } from '@/_components/studio/picker';
import { Drafts, EarlierNotes, useProgressNote } from '@/_components/studio/recovery';
import { marksFor, RunDocument, useAssignment } from '@/_components/studio/runs';
import { canMark } from '@/_components/studio/task';
import { getRun, listDocs, listRuns, type Schema } from '@/api/http';
import { documentLink, documentsPath } from '@/api/routes';
import { draftGuard } from '@/route';

import {
  type Controls,
  evidenceFields,
  evidenceIssue,
  reviewRunLabel,
  type StepProps,
} from './model';
import { usePicker } from './picker';
import { RunSelect } from './start';
import * as S from './styles';

export const docsAppend = 'docs_append';

type Props = Controls & { busy: boolean };
type Summary = Schema['DocumentSummary'];

const filterOptions = createFilterOptions<Summary>({
  trim: true,
  stringify: ({ id, title }) => id + ' ' + title,
});

function Documents({
  id,
  documents,
  select,
}: {
  id: string;
  documents: Summary[];
  select: (id: string) => void;
}) {
  const item = documents.find((doc) => doc.id === id);
  const picker = usePicker<Summary>(id, (doc) => {
    select(doc?.id ?? '');
  });
  if (!documents.length && !id)
    return (
      <p>
        No authored documents yet. <a href={'#' + documentsPath}>Open Docs</a>
      </p>
    );
  return (
    <>
      <Autocomplete
        {...picker}
        options={documents}
        filterOptions={filterOptions}
        getOptionLabel={(doc) => doc.id}
        value={item ?? null}
        renderOption={({ key, ...props }, doc) => (
          <li key={key} {...props}>
            <CatalogLabel>
              {doc.id}
              <small>
                {doc.title}
                {doc.stale && ' · ' + reviewLabel}
              </small>
            </CatalogLabel>
          </li>
        )}
        renderInput={(params) => (
          <TextField {...params} required label="Document" placeholder="Search by title or ID" />
        )}
      />
      {id && !item && <Alert severity="warning">Document {id} is unavailable.</Alert>}
      {item && (
        <S.Links>
          <strong>{item.title}</strong>
          <a href={documentLink(id)}>{item.stale ? 'Review before appending' : 'Open document'}</a>
        </S.Links>
      )}
    </>
  );
}

type Draft = { id: string; body: string };

function DocumentForm({
  draft,
  change,
  clear,
  submit,
  busy,
  revision,
}: Props & {
  draft: Draft;
  change: (draft: Draft) => void;
}) {
  const { data, error } = useRead(listDocs, revision);
  const { body, id } = draft;
  const documents = data?.documents.filter(
    (doc) => !(doc.template === 'workflow' && doc.workflow_id),
  );
  const ready = documents?.some((doc) => doc.id === id && !doc.stale);
  const issue = body.includes('\0')
    ? 'Remove null characters.'
    : body && !trimWhitespace(body)
      ? 'Enter Markdown to append.'
      : undefined;

  function select(next: string) {
    if (id && id !== next && !draftGuard.canLeave(!!body)) return;
    clear();
    change({ id: next, body: id && id !== next ? '' : body });
  }

  return (
    <>
      {documents ? (
        <Documents {...{ id, documents, select }} />
      ) : (
        <Status label={progress.documents} error={error} />
      )}
      <Markdown
        label="Markdown to append"
        value={body}
        onChange={(text) => {
          change({ id, body: text });
        }}
        readOnly={busy}
      />
      {issue && <Alert severity="warning">{issue}</Alert>}
      <Button
        variant="contained"
        disabled={busy || !ready || !body || !!issue}
        onClick={() => {
          submit({ id, body }, () => {
            change({ id, body: '' });
          });
        }}
      >
        Append Markdown
      </Button>
    </>
  );
}

function Contribution({ run, item, submit, busy }: StepProps & { busy: boolean }) {
  const [body, write] = useProgressNote(run, item);
  const prompt = evidenceFields(run, item);
  const issue = evidenceIssue(item, body);
  if (item.status === 'blocked')
    return <Alert severity="warning">Resolve the blocker and mark this task active first.</Alert>;
  if (item.operation === 'approval' || !marksFor(run, item).includes('done'))
    return <Alert severity="info">This task requires a decision in the run.</Alert>;
  return (
    <>
      {prompt && <p>{prompt.helperText}</p>}
      <Markdown
        label={prompt?.label ?? 'Final evidence (Markdown)'}
        value={body}
        onChange={write}
        readOnly={busy}
      />
      {issue && <Alert severity="warning">{issue}</Alert>}
      <Button
        variant="contained"
        disabled={busy || !!issue || !canMark(item, 'done', body)}
        onClick={() => {
          submit({ workflow_id: run.id, position: item.position, body }, () => {
            write('');
          });
        }}
      >
        Submit task as done
      </Button>
    </>
  );
}

function TaskForm({ run, clear, submit, busy }: Props & { run: Run }) {
  const { selected: item, picker } = useAssignment(run, clear);
  return (
    <>
      <S.Links>
        <a href={runLink(run.id)}>{reviewRunLabel(run.id)}</a>
        <RunDocument run={run} />
      </S.Links>
      <EarlierNotes run={run} />
      {run.superseded_by || !current(run) ? (
        <Alert severity="info">This run is read-only.</Alert>
      ) : !run.document_id ? (
        <Alert severity="info">This run has no document. Record progress on its checklist.</Alert>
      ) : item ? (
        <>
          {picker}
          <strong>
            {item.position} · {item.stage} / {item.task.id} · {item.status}
          </strong>
          <p>{item.task.description}</p>
          <Contribution key={item.position} {...{ run, item, submit, busy }} />
        </>
      ) : (
        <p>No ready tasks.</p>
      )}
    </>
  );
}

function WorkflowForm({
  id,
  select,
  ...props
}: Props & { id?: number; select: (id?: number) => void }) {
  const list = useRead(listRuns, props.revision);
  const available = list.data?.some((row) => row.id === id);
  const detail = useRead(getRun, available ? id : undefined, props.revision);
  if (!list.data) return <Status label={progress.runs} error={list.error} />;
  if (!list.data.length && !id) return <p>Start a workflow to submit task evidence.</p>;
  return (
    <>
      <RunSelect {...{ id, select }} runs={list.data} />
      {available &&
        (detail.data ? (
          <TaskForm run={detail.data} {...props} />
        ) : (
          <Status label={progress.run} error={detail.error} />
        ))}
    </>
  );
}

export function DocsAppend({ revision, ...props }: Props) {
  const [workflow, choose] = useState(false);
  const [draft, change] = useState({ id: '', body: '' });
  const [id, select] = useState<number>();
  const [attempt, retry] = useState(0);
  const dirty = !!useContext(Drafts)?.unsaved || !!draft.body;
  const controls = { ...props, revision: revision + attempt };
  return (
    <>
      <draftGuard.UnsavedChanges dirty={dirty} saving={props.busy} />
      <TextField
        label="Append to"
        select
        slotProps={{ select: { native: true } }}
        value={workflow ? 'workflow' : 'document'}
        onChange={(event) => {
          props.clear();
          choose(event.target.value === 'workflow');
        }}
      >
        <option value="document">Document</option>
        <option value="workflow">Workflow task</option>
      </TextField>
      {workflow ? (
        <WorkflowForm
          {...controls}
          id={id}
          select={(next) => {
            props.clear();
            select(next);
          }}
        />
      ) : (
        <DocumentForm {...controls} {...{ draft, change }} />
      )}
      <Button
        onClick={() => {
          props.clear();
          retry((n) => n + 1);
        }}
      >
        Refresh
      </Button>
    </>
  );
}
