import { Chips } from "../styles";
import { useState } from "react";
import { Markdown, MarkdownPreview } from "@/_components/markdown";
import { Files } from "./files";
import { dirty, problem, type Catalog, type Draft, type Session } from "@/pages/docs/model";

type Props = {
  readOnly: boolean;
  session: Session;
  catalog: Catalog;
  busy: boolean;
  change: (session: Session) => void;
  submit: () => void;
};

function Review({ session, change }: Pick<Props, "session" | "change">) {
  const { incoming, draft, base } = session;
  const current = incoming ?? base;
  if (!current) return null;
  return (
    <>
      {current.stale && (
        <div className="docs-warning" role="status">
          <b>Added, changed or deleted</b> · Review these paths and remove missing file links.
          {current.changed.map((path) => (
            <div key={path}>
              <code>{path}</code>
            </div>
          ))}
        </div>
      )}
      {incoming && (
        <div className="docs-conflict">
          <b>The saved document or its files changed. Compare before saving your draft.</b>
          <details>
            <summary>Compare with latest saved version</summary>
            <p>Template · {incoming.template}</p>
            <p>Package · {incoming.package ?? "None"}</p>
            <p>Files · {incoming.files.join(", ") || "None"}</p>
            <pre>{incoming.body}</pre>
          </details>
          <div className="docs-row">
            <button
              className="docs-btn"
              onClick={() => {
                change({ base: incoming, draft });
              }}
            >
              Keep editing my draft
            </button>
            <button
              className="docs-btn"
              onClick={() => {
                if (confirm("Discard your draft and load the latest version?"))
                  change({ base: incoming, draft: incoming });
              }}
            >
              Discard draft
            </button>
          </div>
        </div>
      )}
    </>
  );
}

function Identity({ draft, edit }: { draft: Draft; edit: (patch: Partial<Draft>) => void }) {
  return (
    <label className="docs-row">
      Document ID
      <input
        value={draft.id}
        placeholder="api/auth"
        readOnly={draft.template === "goal"}
        onChange={(event) => {
          edit({ id: event.target.value });
        }}
      />
    </label>
  );
}

export function Editor(props: Props) {
  return props.readOnly ? (
    <Preview session={props.session} change={props.change} />
  ) : (
    <Editable {...props} />
  );
}

function Editable({ session, catalog, busy, change, submit }: Props) {
  const { draft, base, incoming } = session;
  const template = catalog.templates.find((item) => item.id === draft.template);
  if (!template) return <p>Unknown template. Refresh document status.</p>;
  const issue = problem(session, template, catalog);
  const modified = dirty(session);
  const disabled = busy || !!issue || !modified || !!incoming;
  function edit(patch: Partial<Draft>) {
    if (!busy) change({ ...session, draft: { ...draft, ...patch } });
  }
  return (
    <div className="docs-editor">
      <div className="docs-bar docs-row">
        <strong className="docs-grow">{base?.id ?? "New document"}</strong>
        <span>{template.id}</span>
        {modified && <small>Unsaved</small>}
        <button className="docs-btn docs-save" disabled={disabled} onClick={submit}>
          Save document
        </button>
      </div>
      <fieldset className="docs-meta" disabled={busy}>
        {!base && <Identity draft={draft} edit={edit} />}
        <Review session={session} change={change} />
        <PackageLink
          allowed={template.package_allowed}
          draft={draft}
          packages={catalog.packages}
          edit={edit}
        />
        <Files
          files={draft.files}
          changed={(incoming ?? base)?.changed ?? []}
          max={template.max_files}
          update={(files) => {
            edit({ files });
          }}
        />
      </fieldset>
      <div className="docs-markdown">
        <Markdown
          label="Document body"
          readOnly={busy}
          value={draft.body}
          onChange={(body) => {
            edit({ body });
          }}
        />
      </div>
      <div className="docs-footer docs-row">
        <span className="docs-grow" role="status">
          {issue}
        </span>
        <span>
          {Array.from(draft.body).length.toLocaleString()} / {template.max_chars.toLocaleString()}
        </span>
      </div>
    </div>
  );
}

function Preview({ session, change }: Pick<Props, "session" | "change">) {
  const { draft } = session;
  const [split, showSplit] = useState(() => window.matchMedia("(min-width: 901px)").matches);
  return (
    <div className="docs-editor">
      <div className="docs-bar docs-row">
        <strong className="docs-grow">{draft.id}.md</strong>
        <button
          className="docs-btn"
          aria-pressed={split}
          onClick={() => {
            showSplit(!split);
          }}
        >
          Split view
        </button>
        <a className="docs-btn docs-save" href={"#/docs/" + encodeURIComponent(draft.id)}>
          Open in editor
        </a>
      </div>
      <div className="docs-meta">
        <Review session={session} change={change} />
        {draft.package && (
          <p>
            Package · <code>{draft.package}</code>
          </p>
        )}
        {draft.files.length > 0 && (
          <div className="docs-row">
            <span>Linked files</span>
            <Chips>
              {draft.files.map((path) => (
                <code key={path}>{path}</code>
              ))}
            </Chips>
          </div>
        )}
      </div>
      {split ? (
        <div className="docs-markdown">
          <Markdown
            readOnly
            hideBar
            label="Document"
            value={draft.body}
            onChange={() => undefined}
          />
        </div>
      ) : (
        <article className="docs-article">
          <MarkdownPreview value={draft.body} />
        </article>
      )}
    </div>
  );
}

function PackageLink({
  allowed,
  draft,
  packages,
  edit,
}: {
  draft: Draft;
  allowed: boolean;
  packages: string[];
  edit: (patch: Partial<Draft>) => void;
}) {
  if (!allowed || (!packages.length && !draft.package)) return null;
  return (
    <div className="docs-package">
      <label className="docs-row">
        <b>Package</b>
        <select
          value={draft.package ?? ""}
          title={draft.package ?? "Link a package"}
          onChange={(event) => {
            edit({ package: event.target.value || null });
          }}
        >
          <option value="">No package</option>
          {draft.package && !packages.includes(draft.package) && (
            <option value={draft.package}>Missing · {draft.package}</option>
          )}
          {packages.map((path) => (
            <option key={path} value={path}>
              {path}
            </option>
          ))}
        </select>
      </label>
      {draft.package && (
        <small>
          Tracks Git-visible files, including additions and deletions. Excludes nested packages and
          ignored files.
        </small>
      )}
    </div>
  );
}
