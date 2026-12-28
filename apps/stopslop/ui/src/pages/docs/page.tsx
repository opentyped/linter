import HideList from '@mui/icons-material/MenuOpen';
import ShowList from '@mui/icons-material/ViewSidebarOutlined';
import IconButton from '@mui/material/IconButton';
import Tab from '@mui/material/Tab';
import Tabs from '@mui/material/Tabs';
import { useEffect, useRef, useState } from 'react';
import { useLocation, useNavigate } from 'react-router';

import { DraftNotice, libraryId } from '@/_components/library';
import { Loading } from '@/_components/loading';
import { Status } from '@/_components/status';
import { annotationsPath, docsAddress, documentsPath, templatesPath } from '@/api/routes';
import Annotations from '@/pages/annotations/page';
import { draftGuard, useRoute } from '@/route';
import { useResource } from '@/store/app';

import { Editor } from './_components/editor';
import { Library } from './_components/library';
import { Templates } from './_components/templates';
import { type Template, templates } from './model';
import { useDocuments } from './session';
import { DocsPage, Workspace } from './styles';

type Mode = 'read' | 'save' | 'templates' | 'workspace';

const tabs = [
  { path: documentsPath, label: 'Documents' },
  { path: annotationsPath, label: 'Annotations' },
  { path: templatesPath, label: 'Templates' },
];

function useTabNavigation(tab: string) {
  const navigate = useNavigate();
  const { pathname } = useLocation();
  const paths = useRef(new Map<string, string>());
  useEffect(() => {
    if (tab === annotationsPath && pathname.endsWith('/new')) return;
    if (pathname.startsWith(tab + '/') || pathname === tab) paths.current.set(tab, pathname);
  }, [tab, pathname]);
  return (path: string) => {
    void navigate(paths.current.get(path) ?? path);
  };
}

export function Docs({ mode = 'workspace' }: { mode?: Mode } = {}) {
  const { section, detail, session } = useRoute();
  const { tab, key } = docsAddress(section, detail);
  const openTab = useTabNavigation(tab);
  const [collapsed, hideList] = useState<string>();
  const expanded = collapsed !== session;
  const toggle = expanded ? 'Hide list' : 'Show list';
  const active = tabs.find(({ path }) => path === tab)?.label ?? 'Documents';
  if (mode !== 'workspace') return <DocumentsPane mode={mode} />;
  return (
    <Workspace data-list={expanded ? 'visible' : 'hidden'}>
      <header>
        <Tabs
          value={tab}
          aria-label="Docs"
          variant="scrollable"
          allowScrollButtonsMobile
          onChange={(_, path: string) => {
            openTab(path);
          }}
        >
          {tabs.map(({ path, label }) => (
            <Tab
              key={path}
              label={label}
              value={path}
              id={'tab-' + label}
              aria-controls={tab === path ? 'panel-' + label : undefined}
            />
          ))}
        </Tabs>
        <IconButton
          aria-label={toggle}
          title={toggle}
          size="small"
          aria-expanded={expanded}
          aria-controls={libraryId}
          onClick={() => {
            hideList(expanded ? session : undefined);
          }}
        >
          {expanded ? <HideList fontSize="small" /> : <ShowList fontSize="small" />}
        </IconButton>
      </header>
      <div role="tabpanel" id={'panel-' + active} aria-labelledby={'tab-' + active}>
        {tab === annotationsPath ? (
          <Annotations key={session} />
        ) : (
          <DocumentsPane mode={tab === templatesPath ? 'templates' : 'workspace'} template={key} />
        )}
      </div>
    </Workspace>
  );
}

function DocumentsPane({ mode, template }: { mode: Mode; template?: string }) {
  const { session } = useRoute();
  const [added, setAdded] = useState<Template[]>([]);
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
  const items = [
    ...(data ?? []),
    ...added.filter((item) => !data?.some((saved) => saved.id === item.id)),
  ];
  if (mode === 'templates')
    return (
      <Templates
        key={session}
        templates={items}
        requested={template}
        onCreated={(template) => {
          setAdded((list) => [...list, template]);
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
  const { catalog, message, retry } = state;
  const missing =
    !readOnly &&
    state.session &&
    !loadingTemplates &&
    !catalog.templates.some((item) => item.id === state.session?.draft.template);
  const [stale, setStale] = useState(false);
  return (
    <DocsPage>
      <Library
        {...{ stale, setStale }}
        {...catalog}
        {...state}
        readOnly={readOnly || !catalog.templates.length}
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
          <DocumentDetail {...{ state, readOnly, stale }} />
        )}
      </div>
    </DocsPage>
  );
}

function DocumentDetail({
  state,
  readOnly,
  stale,
}: {
  state: DocumentState;
  readOnly: boolean;
  stale: boolean;
}) {
  const { session, selected, modified, saving } = state;
  if (!session) return <EmptyDocument state={state} />;
  const outside = stale && session.base && !session.base.stale;
  if (outside && !(modified || saving || session.incoming))
    return <p>Select a document that needs review or clear the filter.</p>;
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
  if (state.busy) return <Loading label="Loading documents…" />;
  if (state.awaitingGoal) return <p>Creating the goal requires the goal template.</p>;
  return state.message ? null : <p>Select a document to view it.</p>;
}
