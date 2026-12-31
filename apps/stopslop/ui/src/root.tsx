import { createTheme, ThemeProvider } from '@mui/material/styles';
import useMediaQuery from '@mui/material/useMediaQuery';
import { lazy, Suspense, useCallback, useMemo, useRef, useState } from 'react';
import { RouterProvider } from 'react-router';

import { controls } from './_components/controls';
import { useKnowledge } from './_components/design/knowledge';
import { GraphStatus } from './_components/design/tabs';
import { Loading } from './_components/loading';
import { SetupPanel } from './_components/report';
import { type Architecture, Status, unavailable } from './_components/status';
import type { View } from './_components/studio/library';
import { getArchitecture, listTools } from './api/http';
import { check, load } from './api/read';
import { annotationSection, docsAddress, graphPath } from './api/routes';
import { toolLabel } from './api/tools';
import { Layout, pageAt } from './layout';
import { Overview } from './pages/overview/page';
import { selectedTool, Tools } from './pages/tools/page';
import { createAppRouter, Navigation, useNavigationGuard, useRoute, workflowView } from './route';
import { ProjectVersion, useResource } from './store/app';
import { fontFamily } from './theme';

const KnowledgeGraph = lazy(async () => ({
  default: (await import('./pages/design/page')).KnowledgeGraph,
}));
const Ontology = lazy(() => import('./pages/ontology/page'));
const Flows = lazy(async () => ({ default: (await import('./pages/flows/page')).Flows }));
const Docs = lazy(async () => ({ default: (await import('./pages/docs/page')).Docs }));
const Logs = lazy(async () => ({ default: (await import('./pages/logs/page')).Logs }));
const Findings = lazy(async () => ({ default: (await import('./pages/issues/page')).Findings }));
const Spec = lazy(async () => ({ default: (await import('./pages/rules/page')).Spec }));
const Skills = lazy(() => import('./pages/skills/page'));
const Workflows = lazy(() => import('./pages/workflows/page'));
const LayersPage = lazy(async () => ({
  default: (await import('./pages/layers/page')).LayersPage,
}));
const router = createAppRouter([{ path: '*', Component: Workspace }]);

export function Root() {
  const dark = useMediaQuery('(prefers-color-scheme: dark)');
  const theme = useMemo(
    () =>
      createTheme({
        palette: {
          mode: dark ? 'dark' : 'light',
          primary: { main: dark ? '#91baff' : '#245ec7' },
          divider: dark ? '#333336' : '#e6e6e8',
        },
        typography: {
          fontFamily,
          fontSize: 13,
          button: { textTransform: 'none', fontWeight: 600 },
        },
        shape: { borderRadius: 7 },
        components: controls,
      }),
    [dark],
  );
  return (
    <ThemeProvider theme={theme}>
      <RouterProvider router={router} />
    </ThemeProvider>
  );
}

function useProject(page: string) {
  const [{ version, previousSetup }, reload] = useState<{
    version: number;
    previousSetup?: Architecture['setup'];
  }>({ version: 0 });
  const reports = ['overview', 'rules', 'layers', 'issues'].includes(page);
  const arch = useResource(getArchitecture, version, reports);
  const setup = arch.data ? arch.data.setup : previousSetup;

  // Leaving the page can cancel a recheck. Only a completed check permits reuse.
  const checked = useRef(0);
  const readIssues = useCallback(
    async (signal: AbortSignal) => {
      const report = await check(signal, checked.current === version);
      if (!signal.aborted) checked.current = version;
      return report;
    },
    [version],
  );

  function refresh() {
    reload((current) => ({ version: current.version + 1, previousSetup: setup }));
  }

  const blocked = arch.data && unavailable(arch);
  const ready = !!arch.data && !blocked;
  const repo = useResource(load, version, ready && page === 'layers');
  const report = useResource(
    readIssues,
    version,
    ready && ['overview', 'layers', 'issues'].includes(page),
  );
  const skipped = report.data?.unasked ?? [];
  const problems = { data: report.data?.problems, error: report.error };

  return { arch, setup, version, refresh, skipped, problems, blocked, repo };
}

function useTools(active: boolean) {
  const [attempt, retry] = useState(0);
  const enabled = active || attempt > 0;
  const tools = useResource(listTools, attempt, enabled, 'session');
  return {
    ...tools,
    request() {
      if (!enabled || tools.error) retry((n) => n + 1);
    },
  };
}

function destination(section: string | undefined, detail: string) {
  if (section === 'docs' || section === annotationSection) return docsAddress(section, detail).tab;
  if (section === 'workflows') return '/' + workflowView(detail) + 's';
  return '/' + (section ?? '');
}

function usePage() {
  const { section, detail, session } = useRoute();
  const tools = useTools(section === 'tools');
  if (section === 'tools') {
    const active = selectedTool(tools.data, detail)?.name;
    const title = active ? toolLabel(active) : 'Tools';
    return { page: section, path: '/tools', title, active, detail, session, tools };
  }
  const target = destination(section, detail);
  const [path, title, , page] = pageAt(target);
  return { page, path, title, detail, session, tools };
}

function Design({
  page,
  detail,
  design,
}: {
  page: 'ontology' | 'graph';
  detail: string;
  design: ReturnType<typeof useKnowledge>;
}) {
  const { view, ...state } = design;
  if (!view) return <GraphStatus path={`/${page}`} error={state.error} reload={state.reload} />;
  const props = { ...state, view, detail };
  switch (page) {
    case 'ontology':
      return <Ontology {...props} />;
    case 'graph':
      return <KnowledgeGraph key={graphPath(view)} {...props} />;
  }
}

function Workspace() {
  const navigation = useNavigationGuard();
  const switchView = useRef<((view: View) => void) | null>(null);
  const { page, path, title, active, detail, session, tools } = usePage();
  const { arch, setup, version, refresh, skipped, problems, blocked, repo } = useProject(page);

  const design = useKnowledge(page, detail, version);

  function content() {
    switch (page) {
      case 'ontology':
      case 'graph':
        return <Design {...{ page, detail, design }} />;
      case 'flows':
        return <Flows detail={detail} />;
      case 'docs':
        return <Docs />;
      case 'skills':
        return <Skills key={session} />;
      case 'workflows':
        return <Workflows key={session} switchView={switchView} onProjectChange={refresh} />;
      case 'tools':
        return <Tools onProjectChange={refresh} tools={tools} active={detail} />;
      case 'logs':
        return <Logs />;
      default:
        return setup ? (
          <SetupPanel
            setup={setup}
            refresh={refresh}
            refreshing={!arch.data && !arch.error}
            error={arch.error}
          />
        ) : (
          reports()
        );
    }
  }

  function reports() {
    switch (page) {
      case 'rules':
        return <Spec key={session} arch={arch} retry={refresh} />;
      case 'issues':
        return <Findings retry={refresh} skipped={skipped} problems={problems} arch={arch} />;
      case 'layers':
        return blocked ? (
          <Status error={blocked} />
        ) : (
          <LayersPage
            key={session}
            address={detail}
            map={arch.error ? { error: arch.error } : repo}
            problems={problems.data ?? null}
            problemError={problems.error}
            skipped={skipped}
            onReload={refresh}
          />
        );
      case 'overview':
        return <Overview {...{ arch, problems, skipped }} retry={refresh} />;
    }
  }

  return (
    <Layout {...{ page, path, title, active, tools, switchView }} links={design.links}>
      <Navigation value={navigation}>
        <ProjectVersion value={version}>
          <Suspense fallback={<Loading label={`Loading ${title.toLowerCase()}…`} />}>
            {content()}
          </Suspense>
        </ProjectVersion>
      </Navigation>
    </Layout>
  );
}
