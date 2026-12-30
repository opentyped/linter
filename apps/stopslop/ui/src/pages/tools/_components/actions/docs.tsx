import { Alert, Autocomplete, Button, createFilterOptions, TextField } from '@mui/material';
import { useState } from 'react';

import { reviewLabel } from '@/_components/library';
import { progress } from '@/_components/loading';
import { Markdown } from '@/_components/markdown';
import { trimWhitespace } from '@/_components/markdown/whitespace';
import { Status } from '@/_components/status';
import { useRead } from '@/_components/studio/history';
import { CatalogLabel } from '@/_components/studio/picker';
import { listDocs, type Schema } from '@/api/http';
import { documentLink, documentsPath } from '@/api/routes';
import { draftGuard } from '@/route';

import type { Controls } from './model';
import { usePicker } from './picker';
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
  const documents = data?.documents;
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

export function DocsAppend({ revision, ...props }: Props) {
  const [draft, change] = useState({ id: '', body: '' });
  const [attempt, retry] = useState(0);
  return (
    <>
      <draftGuard.UnsavedChanges dirty={!!draft.body} saving={props.busy} />
      <DocumentForm {...props} revision={revision + attempt} {...{ draft, change }} />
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
