import { useState } from "react";
import type { Catalog, Summary, Template } from "../model";

type Props = Pick<Catalog, "documents" | "templates"> & {
  readOnly: boolean;
  selected?: string;
  busy: boolean;
  open: (id: string) => void;
  create: (template: Template) => void;
};

export function Library({ documents, templates, selected, busy, open, create, readOnly }: Props) {
  const [stale, setStale] = useState(false);
  const review = documents.filter((doc) => doc.stale);
  const visible = stale ? review : documents;
  return (
    <aside className="docs-library">
      {!readOnly && <NewDocument {...{ templates, busy, create }} />}
      <StatusFilter
        all={documents.length}
        count={review.length}
        stale={stale}
        setStale={setStale}
      />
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
        {!busy && !visible.length && (
          <small>{documents.length ? "No stale documents." : "No documents yet."}</small>
        )}
      </div>
    </aside>
  );
}

type GroupProps = Pick<Props, "selected" | "busy" | "open"> & { name: string; docs: Summary[] };
function Group({ name, docs, selected, busy, open }: GroupProps) {
  if (!docs.length) return null;
  return (
    <section>
      {(docs.length > 1 || docs[0]?.title.toLowerCase() !== name.toLowerCase()) && (
        <div className="docs-group">
          {name} <span>{docs.length}</span>
        </div>
      )}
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
            {doc.stale && <span data-changed="true">Stale</span>}
          </span>
          {doc.title && doc.title.toLowerCase() !== doc.id.toLowerCase() && <small>{doc.id}</small>}
        </button>
      ))}
    </section>
  );
}

function NewDocument({ templates, busy, create }: Pick<Props, "templates" | "busy" | "create">) {
  const [adding, setAdding] = useState(false);
  return (
    <>
      <button
        className="docs-btn docs-new"
        disabled={busy}
        aria-expanded={adding}
        onClick={() => {
          setAdding(!adding);
        }}
      >
        {adding ? "Cancel" : "+ New document"}
      </button>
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

function StatusFilter({
  all,
  count,
  stale,
  setStale,
}: {
  all: number;
  count: number;
  stale: boolean;
  setStale: (value: boolean) => void;
}) {
  return (
    <div className="docs-row">
      <button
        className="docs-btn"
        aria-pressed={!stale}
        onClick={() => {
          setStale(false);
        }}
      >
        All {all}
      </button>
      <button
        className="docs-btn"
        aria-pressed={stale}
        onClick={() => {
          setStale(true);
        }}
      >
        Stale {count}
      </button>
    </div>
  );
}
