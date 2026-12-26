import { request } from "./api/http";
import { lazy, Suspense, useMemo, useState } from "react";
import { Layout, pages } from "./layout";
import LinearProgress from "@mui/material/LinearProgress";
import useMediaQuery from "@mui/material/useMediaQuery";
import { ThemeProvider, createTheme } from "@mui/material/styles";
import { check, load } from "./api/read";
import { useRoute, decode } from "./route";
import { ProjectVersion, useResource } from "./store/app";
import { Overview } from "./pages/overview/page";
import { Findings } from "./pages/issues/page";
import { Spec } from "./pages/rules/page";
import type { Tool } from "./api/http";
import { Status, unavailable, type Architecture } from "./_components/status";

const Docs = lazy(async () => ({ default: (await import("./pages/docs/page")).Docs }));
const Skills = lazy(() => import("./pages/skills/page"));
const Workflows = lazy(() => import("./pages/workflows/page"));
const Tools = lazy(async () => ({ default: (await import("./pages/tools/page")).Tools }));
const Look = lazy(async () => ({ default: (await import("./pages/layers/page")).Look }));
const architecture = () => request<Architecture>("/api/architecture");
const catalog = () => request<Tool[]>("/api/tools");
export function Root() {
  const dark = useMediaQuery("(prefers-color-scheme: dark)");
  const theme = useMemo(
    () =>
      createTheme({
        palette: {
          mode: dark ? "dark" : "light",
          primary: { main: dark ? "#91baff" : "#245ec7" },
          divider: dark ? "#343942" : "#e2e6ed",
        },
        typography: {
          fontFamily: "system-ui,sans-serif",
          fontSize: 13,
          button: { textTransform: "none", fontWeight: 600 },
        },
        shape: { borderRadius: 7 },
        components: {
          MuiButton: { defaultProps: { size: "small", disableElevation: true } },
          MuiTextField: { defaultProps: { size: "small" } },
          MuiTab: { styleOverrides: { root: { minHeight: 40 } } },
          MuiTabs: { styleOverrides: { root: { minHeight: 40 } } },
        },
      }),
    [dark],
  );
  return (
    <ThemeProvider theme={theme}>
      <Workspace />
    </ThemeProvider>
  );
}

function Workspace() {
  const [section, raw] = useRoute();
  const [page, title] = pages.find(([id]) => id === section) ?? pages[0];
  const [version, reload] = useState(0);
  const refresh = () => {
    reload((n) => n + 1);
  };
  const arch = useResource(architecture, version);
  const ready = !!arch.data && !unavailable(arch);
  const repo = useResource(load, version, ready && ["overview", "layers"].includes(page));
  const report = useResource(
    check,
    version,
    ready && ["overview", "layers", "issues"].includes(page),
  );
  const skipped = report.data?.unasked ?? [];
  const problems = { data: report.data?.problems, error: report.error };
  const tools = useResource(catalog, 0);
  const project = arch.data?.project ?? repo.data?.name ?? "Project";
  const detail = decode(raw);
  function content() {
    switch (page) {
      case "docs":
        return <Docs />;
      case "skills":
        return <Skills />;
      case "workflows":
        return <Workflows />;
      case "tools":
        return <Tools tools={tools} active={detail} />;
      case "rules":
        return <Spec arch={arch} />;
      case "issues":
        return (
          <Findings
            skipped={skipped}
            problems={problems}
            arch={arch}
            accepted={detail === "accepted"}
          />
        );
      case "layers":
        return repo.data ? (
          <Look
            key={detail}
            address={detail}
            repo={repo.data}
            problems={problems.data ?? null}
            problemError={problems.error}
            onReload={refresh}
          />
        ) : (
          <Status error={repo.error ?? unavailable(arch)} />
        );
      case "overview":
        return <Overview {...{ arch, repo, problems, tools }} />;
    }
  }
  return (
    <Layout {...{ page, title, project, refresh, skipped }}>
      <ProjectVersion value={version}>
        <Suspense fallback={<LinearProgress />}>{content()}</Suspense>
      </ProjectVersion>
    </Layout>
  );
}
