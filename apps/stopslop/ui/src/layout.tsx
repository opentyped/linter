import styled from '@emotion/styled';
import Workflows from '@mui/icons-material/AccountTreeOutlined';
import Flows from '@mui/icons-material/AltRouteOutlined';
import Skills from '@mui/icons-material/AutoStoriesOutlined';
import Tasks from '@mui/icons-material/ChecklistOutlined';
import Close from '@mui/icons-material/Close';
import Annotations from '@mui/icons-material/CommentOutlined';
import Documents from '@mui/icons-material/DescriptionOutlined';
import Issues from '@mui/icons-material/ErrorOutlineOutlined';
import GridView from '@mui/icons-material/GridView';
import Runs from '@mui/icons-material/History';
import Graph from '@mui/icons-material/HubOutlined';
import Layers from '@mui/icons-material/LayersOutlined';
import Menu from '@mui/icons-material/Menu';
import HideList from '@mui/icons-material/MenuOpen';
import Rules from '@mui/icons-material/Rule';
import Ontology from '@mui/icons-material/SchemaOutlined';
import Logs from '@mui/icons-material/SubjectOutlined';
import Templates from '@mui/icons-material/TextSnippetOutlined';
import ShowList from '@mui/icons-material/ViewSidebarOutlined';
import { Button, Drawer, IconButton, useMediaQuery } from '@mui/material';
import type { MouseEvent, ReactNode, RefObject } from 'react';
import { useEffect, useRef, useState } from 'react';
import { Link, useLocation, useNavigate } from 'react-router';

import { usePopup } from './_components/popup';
import type { View } from './_components/studio/library';
import { annotationsPath, documentsPath, templatesPath } from './api/routes';
import { toolGroups } from './api/tools';
import { type ToolList, ToolNavigation } from './pages/tools/page';
import { clickedLink, libraryId, useRoute } from './route';

const groups = {
  Project: [
    ['/overview', 'Overview', GridView, 'overview'],
    ['/layers', 'Layers', Layers, 'layers'],
    ['/rules', 'Rules', Rules, 'rules'],
    ['/issues', 'Issues', Issues, 'issues'],
    ['/logs', 'Logs', Logs, 'logs'],
  ],
  Design: [
    ['/ontology', toolGroups.ontology, Ontology, 'ontology'],
    ['/graph', toolGroups.knowledge, Graph, 'graph'],
    ['/flows', toolGroups.flows, Flows, 'flows'],
  ],
  Library: [
    [documentsPath, toolGroups.docs, Documents, 'docs'],
    [annotationsPath, toolGroups.annotations, Annotations, 'docs'],
    [templatesPath, 'Templates', Templates, 'docs'],
  ],
  Automation: [
    ['/skills', 'Skills', Skills, 'skills'],
    ['/tasks', 'Tasks', Tasks, 'workflows', 'task'],
    ['/workflows', toolGroups.workflow, Workflows, 'workflows', 'workflow'],
    ['/runs', 'Runs', Runs, 'workflows', 'run'],
  ],
} as const;

const pages = Object.values(groups).flat();

export const pageAt = (path: string) => pages.find(([to]) => to === path) ?? groups.Project[0];

type LayoutProps = {
  page: string;
  path: string;
  title: string;
  children: ReactNode;
  tools: ToolList;
  active?: string;
  links?: Record<string, string>;
  switchView: RefObject<((view: View) => void) | null>;
};

const narrow = '(max-width: 1000px)';

const Frame = styled.div`
  height: 100dvh;
  display: grid;
  grid-template-columns: clamp(196px, 14vw, 216px) minmax(0, 1fr);
  grid-template-rows: minmax(0, 1fr);
  @media ${narrow} {
    grid-template-columns: minmax(0, 1fr);
    grid-template-rows: auto minmax(0, 1fr);
    > header {
      display: flex;
      align-items: center;
      justify-content: space-between;
      background: var(--surface);
      border-bottom: 1px solid var(--line);
      padding: 3px 8px;
      min-height: 42px;
    }
  }
`;

const Rail = styled.nav`
  background: var(--surface);
  color: var(--ink);
  height: 100%;
  border-right: 1px solid var(--line);
  padding: 16px 10px;
  overflow: auto;
  overscroll-behavior: contain;
  scrollbar-width: thin;
  > button {
    float: right;
    margin: -8px 0;
  }
  > [role='group'] + [role='group'] {
    margin-top: clamp(12px, 2vh, 23px);
  }
  .group {
    margin: 0 10px 5px;
    color: var(--soft);
    font-size: 11px;
    font-weight: 650;
    line-height: 16px;
    letter-spacing: 0.075em;
    text-transform: uppercase;
  }
  .entry {
    display: flex;
    align-items: center;
    border-radius: 7px;
  }
  .MuiButton-root {
    justify-content: flex-start;
    gap: 10px;
    min-height: clamp(31px, 4.1vh, 36px);
    min-width: 0;
    width: 100%;
    color: var(--ink);
    font-weight: 500;
    font-size: 13px;
    line-height: 1.35;
    text-align: left;
    padding: 4px 9px;
  }
  .MuiButton-root:hover {
    background: var(--plane);
  }
  .MuiButton-root svg {
    font-size: 18px;
    color: var(--soft);
  }
  .entry:has([aria-current]),
  a[aria-current].MuiButton-root {
    background: var(--selected);
  }
  a[aria-current].MuiButton-root,
  a[aria-current] svg {
    color: var(--accent);
    font-weight: 650;
  }
  .MuiButtonBase-root:focus-visible {
    outline: 2px solid var(--focus);
    outline-offset: -2px;
  }
  @media ${narrow} {
    width: min(264px, 88vw);
  }
  @media (pointer: coarse) {
    .MuiButton-root {
      min-height: 42px;
    }
  }
`;

// Shared by reports and tools. The viewport adds no specificity to these defaults.
const Viewport = styled.div`
  overflow: auto;
  min-width: 0;
  &[data-list='hidden'] #${libraryId} {
    display: none;
  }
  & :where(.sheet) {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 18px;
    padding: 24px;
    width: 100%;
    min-width: 0;
  }
  & :where(.sheet) h2 {
    font-size: 19px;
    letter-spacing: -0.4px;
  }
  & :where(.sheet) h3 {
    font-size: 14px;
    font-weight: 650;
  }
  & :where(.sheet) a:not(.MuiButtonBase-root, .card),
  & :where(.sheet) code {
    color: var(--accent);
    text-decoration: none;
  }
  & :where(.sheet) a:hover {
    text-decoration: underline;
  }
  & :where(.sheet) :is(small, summary) {
    color: var(--soft);
    font-size: 12px;
    white-space: pre-wrap;
  }
  & :where(.sheet) summary {
    cursor: pointer;
  }
  & :where(.sheet) pre {
    overflow: auto;
    max-height: 65vh;
    font: var(--editor-size)/1.7 var(--editor);
    tab-size: 2;
  }
  & :where(.sheet) .source {
    padding: 14px;
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: 8px;
    max-height: calc(100dvh - 160px);
  }
  & :where(.source) i {
    display: inline-block;
    width: 4em;
    color: var(--soft);
    font-style: normal;
    user-select: none;
  }
  & :where(.source) span:hover {
    background: var(--selected);
  }
  & :where(.card) {
    background: var(--surface);
    border: 1px solid var(--line);
    padding: 18px;
    border-radius: 10px;
    overflow-wrap: anywhere;
    box-shadow: 0 2px 4px #14264204;
  }
  & :where(.sheet) .MuiTabs-root {
    border-bottom: 1px solid var(--line);
  }
  @media (max-width: 760px) {
    & :where(.sheet, .card) {
      padding: 12px;
    }
    & :where(.sheet) {
      gap: 12px;
    }
  }
`;

export function Layout({ children, ...props }: LayoutProps) {
  const { page, title } = props;
  const { session, detail } = useRoute();
  const navigate = useNavigate();
  const workflows = props.path === '/workflows';
  const phone = useMediaQuery('(max-width: 760px)');
  const key = workflows && phone ? session + '/' + detail : session;
  const [list, setList] = useState<{ key: string; expanded: boolean }>();
  const expanded = list?.key === key ? list.expanded : !(workflows && phone);
  const label = expanded ? 'Hide list' : 'Show list';
  const toggle = (page === 'docs' || workflows) && (
    <IconButton
      aria-label={label}
      title={label}
      size="small"
      aria-expanded={expanded}
      aria-controls={libraryId}
      onClick={() => {
        setList({ key, expanded: !expanded });
      }}
    >
      {expanded ? <HideList fontSize="small" /> : <ShowList fontSize="small" />}
    </IconButton>
  );

  function follow(event: MouseEvent) {
    // SVG links store the destination in href without exposing HTMLAnchorElement.hash.
    const hash = clickedLink(event)?.getAttribute('href');
    if (!hash || hash.startsWith('#//')) return;
    event.preventDefault();
    if (hash !== window.location.hash) void navigate(hash.slice(1));
  }

  return (
    <Frame className="workspace">
      <Sidebar {...props}>{toggle}</Sidebar>
      <Viewport
        className="viewport"
        role="region"
        aria-label={title}
        key={page}
        onClick={follow}
        data-list={expanded ? 'visible' : 'hidden'}
      >
        {children}
      </Viewport>
    </Frame>
  );
}

function useSelect({ page, path, switchView }: LayoutProps, close: () => void) {
  const { detail } = useRoute();
  const navigate = useNavigate();
  const { pathname } = useLocation();
  const paths = useRef(new Map<string, string>());
  useEffect(() => {
    if (page !== 'docs') paths.current.clear();
    else if (path === annotationsPath && pathname.endsWith('/new')) return;
    else if (pathname.startsWith(path + '/') || pathname === path)
      paths.current.set(path, pathname);
  }, [page, path, pathname]);

  const reset =
    detail && ['layers', 'rules', 'issues', 'ontology', 'graph', 'flows'].includes(page);
  return (event: MouseEvent) => {
    const link = clickedLink(event);
    if (!link) return;
    close();
    const target = link.hash.slice(1);
    const view = pageAt(target)[4];
    const remembered = paths.current.get(target);
    if (view && switchView.current) {
      event.preventDefault();
      switchView.current(view);
    } else if (link.hasAttribute('aria-current') && !reset) {
      // Replacing the same root would invalidate a pending editor selection.
      event.preventDefault();
    } else if (remembered && remembered !== target) {
      event.preventDefault();
      void navigate(remembered);
    }
  };
}

function Sidebar(props: LayoutProps) {
  const { title, path, children, tools, active } = props;
  const mobile = useMediaQuery(narrow);
  const { button, anchor, close, label } = usePopup('dialog');
  const open = !!anchor;
  const selected = useRef<HTMLAnchorElement>(null);
  useEffect(() => {
    selected.current?.scrollIntoView({ block: 'nearest' });
  }, [path, mobile, open]);
  const select = useSelect(props, close);
  const rail = (
    <Rail className="rail" aria-label="Workspace" onClickCapture={select}>
      {mobile && (
        <IconButton aria-label="Close navigation" onClick={close}>
          <Close fontSize="small" />
        </IconButton>
      )}
      {Object.entries(groups).map(([group, entries]) => (
        <div role="group" key={group} aria-label={group}>
          <div className="group">{group}</div>
          {entries.map(([to, label, Icon]) => (
            <div className="entry" key={to}>
              <Button
                component={Link}
                ref={path === to ? selected : undefined}
                to={props.links?.[to] ?? to}
                title={label}
                aria-current={path === to ? 'page' : undefined}
              >
                <Icon />
                {label}
              </Button>
              {!mobile && path === to && children}
            </div>
          ))}
        </div>
      ))}
      <div role="group" aria-label="Tools">
        <div className="group">Tools</div>
        <ToolNavigation tools={tools} active={active} />
      </div>
    </Rail>
  );
  if (!mobile) return rail;
  return (
    <>
      <header>
        <Button startIcon={<Menu />} aria-label={'Open navigation, ' + title} {...button}>
          {title}
        </Button>
        {children}
      </header>
      <Drawer open={open} onClose={close} slotProps={{ paper: label }}>
        {rail}
      </Drawer>
    </>
  );
}
