import { useState } from 'react';

import {
  GroupTitle,
  LibrarySidebar,
  NewItem,
  ReviewBadge,
  StatusFilter,
} from '@/_components/library';

import type { Catalog, Summary, Template } from '../model';

type Props = Pick<Catalog, 'documents' | 'templates'> & {
  stale?: boolean;
  setStale?: (value: boolean) => void;
  readOnly: boolean;
  selected?: string;
  busy: boolean;
  message: string;
  open: (id: string) => void;
  create: (template: Template) => void;
};

export function Library({
  documents,
  templates,
  selected,
  busy,
  message,
  open,
  create,
  readOnly,
  stale = false,
  setStale,
}: Props) {
  const review = documents.filter((doc) => doc.stale);
  const visible = stale ? review : documents;
  const choices = documents.some((doc) => doc.id === 'goal')
    ? templates.filter((item) => item.id !== 'goal')
    : templates;
  return (
    <LibrarySidebar label="Documents by template">
      {!readOnly && choices.length > 0 && <NewDocument templates={choices} {...{ busy, create }} />}
      {setStale && (
        <StatusFilter
          all={documents.length}
          count={review.length}
          stale={stale}
          setStale={setStale}
        />
      )}
      <div className="docs-list">
        {Array.from(new Set(visible.map((doc) => doc.template)))
          .sort()
          .map((name) => (
            <Group
              key={name}
              name={name}
              docs={visible.filter((doc) => doc.template === name)}
              {...{ selected, busy, open }}
            />
          ))}
        {!busy && !message && !visible.length && (
          <small>{documents.length ? 'No stale documents.' : 'No documents yet.'}</small>
        )}
      </div>
    </LibrarySidebar>
  );
}

type GroupProps = Pick<Props, 'selected' | 'busy' | 'open'> & { name: string; docs: Summary[] };

function Group({ name, docs, selected, busy, open }: GroupProps) {
  return (
    <details open>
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
          {doc.template_violation && (
            <small title={doc.template_violation}>{doc.template_violation}</small>
          )}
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
