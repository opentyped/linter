import ReviewIcon from '@mui/icons-material/InfoOutlined';
import { useState } from 'react';

import { LibraryFooter, LibraryHeader } from '@/_components/library';
import { Loading, type LoadingLabel } from '@/_components/loading';
import { Markdown, MarkdownPreview } from '@/_components/markdown';
import { draftActions } from '@/_components/status';
import { documentLink, runLink, templatesPath } from '@/api/routes';
import {
  type Catalog,
  dirty,
  type Draft,
  managedRun,
  problem,
  type Session,
} from '@/pages/docs/model';

import { Dependencies, Overview } from './dependencies';
import { TemplateRules } from './template-rules';

type Props = {
  readOnly: boolean;
  session: Session;
  catalog: Catalog;
  busy: boolean;
  operation?: LoadingLabel;
  change: (session: Session) => void;
  submit: () => void;
};

function Review({ session, change, catalog }: Pick<Props, 'session' | 'change' | 'catalog'>) {
  const { incoming, draft, base } = session;
  const current = incoming ?? base;
  if (!current) return null;
  const message = draft.body === current.body && current.template_violation;
  const paths = current.changed;
  return (
    <>
      {(!!message || paths.length > 0) && (
        <div className="docs-warning" role="status">
          <ReviewIcon fontSize="small" />
          <div>
            {message && (
              <span>
                {message}{' '}
                <a href={'#' + templatesPath + '/' + encodeURIComponent(current.template)}>
                  View template
                </a>
              </span>
            )}
            {paths.length > 0 && (
              <details>
                <summary>
                  {paths.length === 1
                    ? 'Review 1 changed path'
                    : `Review ${paths.length} changed paths`}
                </summary>
                {paths.map((path) => (
                  <code key={path}>{path}</code>
                ))}
              </details>
            )}
          </div>
        </div>
      )}
      {incoming && (
        <div className="docs-conflict">
          <b>The document or a linked path changed. Compare before saving your draft.</b>
          <details>
            <summary>Compare with latest saved version</summary>
            <p>Template · {incoming.template}</p>
            <Overview draft={incoming} folders={catalog.folders} />
            <pre>{incoming.body}</pre>
          </details>
          <div className="docs-row">
            <button
              className="docs-btn"
              onClick={() => {
                change({ base: incoming, draft });
              }}
            >
              {draftActions.keep}
            </button>
            <button
              className="docs-btn"
              onClick={() => {
                if (confirm('Discard your draft and load the latest version?'))
                  change({ base: incoming, draft: incoming });
              }}
            >
              {draftActions.discard}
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
        readOnly={draft.template === 'goal'}
        onChange={(event) => {
          edit({ id: event.target.value });
        }}
      />
    </label>
  );
}

export function Editor(props: Props) {
  const { draft } = props.session;
  const run = managedRun(draft);
  if (run)
    return (
      <div className="docs-editor">
        <LibraryHeader>
          <strong className="docs-grow">{draft.id}.md</strong>
          {props.operation && <Loading label={props.operation} inline />}
          <small>Generated · Read-only</small>
          <a className="docs-btn" href={runLink(run)}>
            Open run #{run}
          </a>
        </LibraryHeader>
        <article className="docs-article">
          <MarkdownPreview value={draft.body} />
        </article>
      </div>
    );
  return props.readOnly ? <Preview {...props} showLink /> : <Editable {...props} />;
}

function DocumentStatus({
  operation,
  modified,
  template,
}: {
  operation?: LoadingLabel;
  modified: boolean;
  template: string;
}) {
  if (operation) return <Loading label={operation} inline />;
  return (
    <>
      <span>{template}</span>
      {modified && <small>Unsaved</small>}
    </>
  );
}

function DocumentFooter({
  session,
  limit,
  issue,
}: {
  session: Session;
  limit: number;
  issue?: string;
}) {
  const text = session.draft.body;
  const feedback =
    issue === (session.incoming ?? session.base)?.template_violation ? undefined : issue;
  const words = text.match(/\P{White_Space}+/gu)?.length ?? 0;
  return (
    <LibraryFooter>
      <span className="docs-grow" role={feedback ? 'status' : undefined}>
        {feedback}
      </span>
      <span>
        {words.toLocaleString()} {words === 1 ? 'word' : 'words'}
      </span>
      <span>
        {Array.from(text).length.toLocaleString()} / {limit.toLocaleString()} characters
      </span>
    </LibraryFooter>
  );
}

function Editable({ session, catalog, busy, operation, change, submit }: Props) {
  const { draft, base, incoming } = session;
  const template = catalog.templates.find((item) => item.id === draft.template);
  if (!template) return <Preview {...{ session, change, catalog, operation }} />;
  const issue = problem(session, template, catalog);
  const modified = dirty(session);
  const disabled = busy || !!issue || !modified || !!incoming;

  function edit(patch: Partial<Draft>) {
    if (!busy) change({ ...session, draft: { ...draft, ...patch } });
  }

  return (
    <div className="docs-editor">
      <LibraryHeader>
        <strong className="docs-grow">{base?.id ?? 'New document'}</strong>
        <DocumentStatus operation={operation} modified={modified} template={template.id} />
        <button className="docs-btn docs-save" disabled={disabled} onClick={submit}>
          Save document
        </button>
      </LibraryHeader>
      <fieldset className="docs-meta" disabled={busy} aria-busy={busy}>
        {!base && <Identity draft={draft} edit={edit} />}
        <Review catalog={catalog} session={session} change={change} />
        <Dependencies
          draft={draft}
          linked={!!base?.workflow_id}
          template={template}
          catalog={catalog}
          busy={busy}
          changed={(incoming ?? base)?.changed ?? []}
          edit={edit}
        />
        <TemplateRules template={template} />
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
      <DocumentFooter session={session} limit={template.max_chars} issue={issue} />
    </div>
  );
}

function Preview({
  session,
  change,
  catalog,
  operation,
  showLink = false,
}: Pick<Props, 'session' | 'change' | 'catalog' | 'operation'> & { showLink?: boolean }) {
  const { draft } = session;
  const [split, showSplit] = useState(() => window.matchMedia('(min-width: 901px)').matches);
  return (
    <div className="docs-editor">
      <LibraryHeader>
        <strong className="docs-grow">{draft.id}.md</strong>
        {operation && <Loading label={operation} inline />}
        <button
          className="docs-btn"
          aria-pressed={split}
          onClick={() => {
            showSplit(!split);
          }}
        >
          Split view
        </button>
        {showLink && (
          <a className="docs-btn docs-save" href={documentLink(draft.id)}>
            Open in editor
          </a>
        )}
      </LibraryHeader>
      <div className="docs-meta">
        <Review catalog={catalog} session={session} change={change} />
        <Overview draft={draft} folders={catalog.folders} />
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
