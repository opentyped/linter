import { createTheme, ThemeProvider } from '@mui/material/styles';
import useMediaQuery from '@mui/material/useMediaQuery';
import { lazy, Suspense, useMemo, useState } from 'react';
import { createHashRouter, RouterProvider } from 'react-router';

import { Loading } from './_components/loading';
import { SetupPanel } from './_components/report';
import { type Architecture, Status, unavailable } from './_components/status';
import { getArchitecture, listTools } from './api/http';
import { check, load } from './api/read';
import { annotationSection } from './api/routes';
import { Layout, pages } from './layout';
import { Overview } from './pages/overview/page';
import { Navigation, useNavigationGuard, useRoute } from './route';
import { ProjectVersion, useResource } from './store/app';
import { fontFamily } from './theme';

const Docs = lazy(async () => ({ default: (await import('./pages/docs/page')).Docs }));
const Findings = lazy(async () => ({ default: (await import('./pages/issues/page')).Findings }));
const Spec = lazy(async () => ({ default: (await import('./pages/rules/page')).Spec }));
const Skills = lazy(() => import('./pages/skills/page'));
const Workflows = lazy(() => import('./pages/workflows/page'));
const Tools = lazy(async () => ({ default: (await import('./pages/tools/page')).Tools }));
const LayersPage = lazy(async () => ({
  default: (await import('./pages/layers/page')).LayersPage,
}));
const router = createHashRouter([{ path: '*', Component: Workspace }]);

export function Root() {
  const dark = useMediaQuery('(prefers-color-scheme: dark)');
  const theme = useMemo(
    () =>
      createTheme({
        palette: {
          mode: dark ? 'dark' : 'light',
          primary: { main: dark ? '#91baff' : '#245ec7' },
          divider: dark ? '#343942' : '#e2e6ed',
        },
        typography: {
          fontFamily,
          fontSize: 13,
          button: { textTransform: 'none', fontWeight: 600 },
        },
        shape: { borderRadius: 7 },
        components: {
          MuiButton: { defaultProps: { size: 'small', disableElevation: true } },
          MuiTextField: { defaultProps: { size: 'small' } },
          MuiTab: { styleOverrides: { root: { minHeight: 40 } } },
          MuiTabs: { styleOverrides: { root: { minHeight: 40 } } },
        },
      }),
    [dark],
  );
  return (
    <ThemeProvider theme={theme}>
      <RouterProvider router={router} />
    </ThemeProvider>
  );
}

function useProject() {
  const [{ version, previousSetup }, reload] = useState<{
    version: number;
    previousSetup?: Architecture['setup'];
  }>({ version: 0 });
  const arch = useResource(getArchitecture, version);
  const setup = arch.data ? arch.data.setup : previousSetup;

  function refresh() {
    reload({ version: version + 1, previousSetup: setup });
  }

  return { arch, setup, version, refresh };
}

function Workspace() {
  const navigation = useNavigationGuard();
  const { section, detail, session } = useRoute();
  const active = section === annotationSection ? 'docs' : section;
  const [page, title] = pages.find(([id]) => id === active) ?? pages[0];
  const { arch, setup, version, refresh } = useProject();
  const ready = !!arch.data && !unavailable(arch);
  const repo = useResource(load, version, ready && ['overview', 'layers'].includes(page));
  const report = useResource(
    check,
    version,
    ready && ['overview', 'layers', 'issues'].includes(page),
  );
  const skipped = report.data?.unasked ?? [];
  const problems = { data: report.data?.problems, error: report.error };
  const tools = useResource(listTools, version, ['overview', 'tools'].includes(page), 'session');

  function content() {
    switch (page) {
      case 'docs':
        return <Docs />;
      case 'skills':
        return <Skills key={session} />;
      case 'workflows':
        return <Workflows key={session} target={detail} onProjectChange={refresh} />;
      case 'tools':
        return <Tools onProjectChange={refresh} tools={tools} active={detail} />;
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
        return unavailable(arch) ? (
          <Status error={unavailable(arch)} retry={arch.error ? refresh : undefined} />
        ) : (
          <LayersPage
            key={session}
            address={detail}
            map={repo}
            problems={problems.data ?? null}
            problemError={problems.error}
            skipped={skipped}
            onReload={refresh}
          />
        );
      case 'overview':
        return <Overview {...{ arch, repo, problems, tools, skipped }} retry={refresh} />;
    }
  }

  return (
    <Layout page={page} title={title}>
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
