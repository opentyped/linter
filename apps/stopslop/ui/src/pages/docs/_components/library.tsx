import { useState } from 'react';

import {
  Filters,
  GroupTitle,
  LibrarySidebar,
  NewItem,
  ReviewBadge,
  RunFilter,
  StatusFilter,
} from '@/_components/library';
import { docsSearch, IntentResults, SearchBox, useSearch } from '@/_components/search';

import { type Catalog, managedRun, type Summary, type Template, workflowTemplate } from '../model';

type Props = Pick<Catalog, 'documents' | 'templates'> & {
  stale?: boolean;
  setStale?: (value: boolean) => void;
  run?: number;
  setRun?: (value?: number) => void;
  readOnly: boolean;
  selected?: string;
  busy: boolean;
  saving?: boolean;
  message: string;
  open: (id: string) => void;
  create: (template: Template) => void;
};

export function Library({
  documents,
  templates,
  selected,
  busy,
  saving,
  message,
  open,
  create,
  readOnly,
  stale = false,
  setStale,
  run,
  setRun,
}: Props) {
  const scoped = run ? documents.filter((doc) => doc.workflow_id === run) : documents;
  const review = scoped.filter((doc) => doc.stale);
  const visible = stale ? review : scoped;
  const status = stale ? 'review' : 'all';
  const search = useSearch(docsSearch, visible, status, run, saving);
  const hasGoal = documents.some((doc) => doc.id === 'goal');
  const choices = templates.filter(
    ({ id }) => id !== workflowTemplate && !(hasGoal && id === 'goal'),
  );
  return (
    <LibrarySidebar label="Documents by template">
      {!readOnly && choices.length > 0 && <NewDocument templates={choices} {...{ busy, create }} />}
      <SearchBox state={search} />
      <Filters>
        {setRun && <RunFilter rows={documents} {...{ run, setRun }} />}
        {setStale && (
          <StatusFilter
            all={scoped.length}
            count={review.length}
            status={status}
            setStatus={(value) => {
              setStale(value === 'review');
            }}
          />
        )}
      </Filters>
      <div className="docs-list">
        {search.active ? (
          <IntentResults state={search} openDocument={open} {...{ selected, busy }} />
        ) : (
          <Groups
            docs={visible}
            query={search.query}
            empty={!documents.length}
            {...{ selected, busy, open, message }}
          />
        )}
      </div>
    </LibrarySidebar>
  );
}

function matches(doc: Summary, query: string) {
  return [doc.title, doc.id, doc.template, doc.location, doc.files, doc.folders, doc.workflow_id]
    .flat()
    .join(' ')
    .toLowerCase()
    .includes(query);
}

type GroupProps = Pick<Props, 'selected' | 'busy' | 'open'> & { docs: Summary[] };

function Groups({
  docs: visible,
  query,
  empty,
  message,
  ...controls
}: GroupProps & { query: string; empty: boolean; message: string }) {
  const docs = query ? visible.filter((doc) => matches(doc, query)) : visible;
  if (!docs.length && !controls.busy && !message)
    return <small>{empty ? 'No documents yet.' : 'No matching documents.'}</small>;
  const authored = docs.filter((doc) => !managedRun(doc));
  const runs = docs.filter((doc) => managedRun(doc));
  const groups = Map.groupBy(authored, (doc) => doc.template);
  return (
    <>
      {[...groups]
        .sort(([a], [b]) => a.localeCompare(b))
        .map(([name, items]) => (
          <Group key={name} name={name} docs={items} {...controls} />
        ))}
      {runs.length > 0 && (
        <Group name="Workflow runs" docs={runs} {...controls} collapsed={!query} />
      )}
    </>
  );
}

function Group({
  name,
  docs,
  selected,
  busy,
  open,
  collapsed,
}: GroupProps & { name: string; collapsed?: boolean }) {
  return (
    <details open={!collapsed || docs.some((doc) => doc.id === selected)}>
      <GroupTitle name={name} count={docs.length} />
      {docs.map((doc) => (
        <button
          className="docs-item"
          key={doc.id}
          disabled={busy}
          aria-current={selected === doc.id}
          onClick={() => {
            open(doc.id);
          }}
        >
          <span className="docs-row">
            <span className="docs-grow">{doc.title || doc.id}</span>
            {doc.stale && <ReviewBadge />}
          </span>
          {doc.title && doc.title.toLowerCase() !== doc.id.toLowerCase() && <small>{doc.id}</small>}
        </button>
      ))}
    </details>
  );
}

function NewDocument({ templates, busy, create }: Pick<Props, 'templates' | 'busy' | 'create'>) {
  const [adding, setAdding] = useState(false);
  return (
    <>
      <NewItem
        disabled={busy}
        aria-expanded={adding}
        onClick={() => {
          setAdding(!adding);
        }}
      >
        {adding ? 'Cancel' : '+ New document'}
      </NewItem>
      {adding && (
        <div className="docs-options">
          {templates.map((template) => (
            <button
              className="docs-item"
              key={template.id}
              disabled={busy}
              onClick={() => {
                setAdding(false);
                create(template);
              }}
            >
              <b>{template.id}</b>
              <small>{template.description}</small>
            </button>
          ))}
        </div>
      )}
    </>
  );
}
