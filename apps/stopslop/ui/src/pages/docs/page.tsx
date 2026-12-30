import { useState } from 'react';

import { DraftNotice } from '@/_components/library';
import { Loading, progress } from '@/_components/loading';
import { Status } from '@/_components/status';
import { annotationsPath, docsAddress, templatesPath } from '@/api/routes';
import Annotations from '@/pages/annotations/page';
import { draftGuard, useRoute } from '@/route';
import { useResource } from '@/store/app';

import { Editor } from './_components/editor';
import { Library } from './_components/library';
import { Templates } from './_components/templates';
import { managedRun, type Template, templates } from './model';
import { useDocuments } from './session';
import { DocsPage } from './styles';

type Mode = 'read' | 'save' | 'templates' | 'workspace';

export function Docs({ mode = 'workspace' }: { mode?: Mode } = {}) {
  const { section, detail, session } = useRoute();
  if (mode !== 'workspace') return <DocumentsPane mode={mode} />;
  const { tab, key } = docsAddress(section, detail);
  if (tab === annotationsPath) return <Annotations key={session} />;
  return <DocumentsPane mode={tab === templatesPath ? 'templates' : 'workspace'} template={key} />;
}

function DocumentsPane({ mode, template }: { mode: Mode; template?: string }) {
  const { session } = useRoute();
  const [changes, setChanges] = useState(new Map<string, Template | undefined>());
  const [attempt, retry] = useState(0);
  const { data, error } = useResource(templates, attempt, mode !== 'read');
  if (mode === 'read') return <DocumentWorkspace mode={mode} items={[]} />;
  if (!data && mode === 'templates')
    return (
      <Status
        label="Loading templates…"
        error={error}
        retry={() => {
          retry((n) => n + 1);
        }}
      />
    );
  const catalog = new Map(data?.map((item) => [item.id, item]));
  for (const [id, item] of changes) {
    if (item) catalog.set(id, item);
    else catalog.delete(id);
  }
  const items = [...catalog.values()];
  if (mode === 'templates')
    return (
      <Templates
        key={session}
        templates={items}
        requested={template}
        onChange={(id, item) => {
          setChanges((previous) => new Map(previous).set(id, item));
        }}
      />
    );
  return (
    <DocumentWorkspace
      key={session}
      mode={mode}
      items={items}
      templateError={error}
      loadingTemplates={!data && !error}
      reloadTemplates={() => {
        retry((n) => n + 1);
      }}
    />
  );
}

function DocumentWorkspace({
  mode,
  items,
  templateError,
  loadingTemplates,
  reloadTemplates,
}: {
  mode: Mode;
  items: Template[];
  templateError?: string;
  loadingTemplates?: boolean;
  reloadTemplates?: () => void;
}) {
  const readOnly = mode === 'read';
  const state = useDocuments(readOnly, items);
  return (
    <>
      <draftGuard.UnsavedChanges dirty={state.modified} saving={state.saving} />
      <Documents
        state={state}
        readOnly={readOnly}
        templateError={templateError}
        loadingTemplates={loadingTemplates}
        reloadTemplates={reloadTemplates}
      />
    </>
  );
}

type DocumentState = ReturnType<typeof useDocuments>;
type DocumentProps = {
  state: DocumentState;
  templateError?: string;
  loadingTemplates?: boolean;
  reloadTemplates?: () => void;
  readOnly: boolean;
};

function Documents({
  state,
  readOnly,
  templateError,
  loadingTemplates,
  reloadTemplates,
}: DocumentProps) {
  const { catalog, message, retry, session } = state;
  const missing =
    !readOnly &&
    session &&
    !managedRun(session.draft) &&
    !loadingTemplates &&
    !catalog.templates.some((item) => item.id === session.draft.template);
  const [stale, setStale] = useState(false);
  const [run, setRun] = useState<number>();
  return (
    <DocsPage>
      <Library
        {...{ stale, setStale }}
        {...catalog}
        {...state}
        run={run}
        setRun={setRun}
        readOnly={readOnly}
      />
      <div className="docs-work">
        {(templateError ?? missing) && (
          <div role="alert">
            Templates unavailable. Documents are read-only.{' '}
            <button type="button" className="docs-btn" onClick={reloadTemplates}>
              Retry templates
            </button>
          </div>
        )}
        {message && (
          <div role="alert">
            {message}
            {retry && (
              <button className="docs-btn" onClick={retry}>
                Retry
              </button>
            )}
          </div>
        )}
        {loadingTemplates && state.awaitingGoal ? (
          <Loading label="Loading templates…" />
        ) : (
          <DocumentDetail {...{ state, readOnly, stale, run }} />
        )}
      </div>
    </DocsPage>
  );
}

function DocumentDetail({
  state,
  readOnly,
  stale,
  run,
}: {
  state: DocumentState;
  readOnly: boolean;
  stale: boolean;
  run?: number;
}) {
  const { session, selected, modified, saving } = state;
  if (!session) return <EmptyDocument state={state} />;
  const outside =
    session.base && ((stale && !session.base.stale) || (run && session.base.workflow_id !== run));
  if (outside && !(modified || saving || session.incoming))
    return <p>Select a matching document or clear the filter.</p>;
  return (
    <>
      {outside && <DraftNotice />}
      <Editor
        readOnly={readOnly}
        key={selected ?? 'new:' + session.draft.template}
        {...state}
        session={session}
      />
    </>
  );
}

function EmptyDocument({ state }: { state: DocumentState }) {
  if (state.busy) return <Loading label={progress.documents} />;
  if (state.awaitingGoal) return <p>Creating the goal requires the goal template.</p>;
  return state.message ? null : <p>Select a document to view it.</p>;
}
