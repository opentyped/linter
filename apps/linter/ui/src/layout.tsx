import styled from "@emotion/styled";
import Button from "@mui/material/Button";
import IconButton from "@mui/material/IconButton";
import type { ReactNode } from "react";
import GridView from "@mui/icons-material/GridView";
import Layers from "@mui/icons-material/LayersOutlined";
import Rules from "@mui/icons-material/Rule";
import Issues from "@mui/icons-material/ErrorOutlineOutlined";
import ToolsIcon from "@mui/icons-material/Terminal";
import DocsIcon from "@mui/icons-material/DescriptionOutlined";
import Skills from "@mui/icons-material/AutoStoriesOutlined";
import Workflows from "@mui/icons-material/AccountTreeOutlined";
import Refresh from "@mui/icons-material/Refresh";

export const pages = [
  ["overview", "Overview", GridView],
  ["layers", "Layers", Layers],
  ["rules", "Rules", Rules],
  ["issues", "Issues", Issues],
  ["tools", "Tools", ToolsIcon],
  ["docs", "Docs", DocsIcon],
  ["skills", "Skills", Skills],
  ["workflows", "Workflows", Workflows],
] as const;

type LayoutProps = {
  page: string;
  title: string;
  project: string;
  refresh: () => void;
  children: ReactNode;
};

const Frame = styled.div`
  height: 100dvh;
  display: grid;
  grid-template-columns: 192px minmax(0, 1fr);
  grid-template-rows: minmax(0, 1fr);

  @media (max-width: 1000px) {
    grid-template-columns: 62px minmax(0, 1fr);
  }
`;

const Rail = styled.nav`
  background: var(--surface);

  display: flex;
  flex-direction: column;
  gap: 4px;
  border-right: 1px solid var(--line);
  padding: 12px;
  overflow: auto;
  a.MuiButton-root {
    justify-content: start;
    gap: 12px;
    min-height: 37px;
    color: var(--soft);
    font-size: 13px;
    padding: 0 14px;
  }
  a[aria-current].MuiButton-root {
    background: var(--selected);
    color: var(--accent);
  }
  a[href="#/tools"] {
    margin-top: 20px;
  }

  @media (max-width: 1000px) {
    padding: 12px 7px;
    a.MuiButton-root {
      min-width: 0;
      justify-content: center;
    }
    span:not(.MuiTouchRipple-root) {
      display: none;
    }
  }
`;

const Project = styled.div`
  margin-top: auto;
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 6px;
  padding-top: 8px;
  border-top: 1px solid var(--line);
  font-size: 12px;
  color: var(--soft);
  span {
    flex: 1;
    margin-left: 14px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
`;

// Shared by reports and tools. The viewport adds no specificity to these defaults.
const Viewport = styled.div`
  overflow: auto;
  min-width: 0;

  & :where(.sheet) {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 18px;
    padding: 24px;
    max-width: 1360px;
    margin: auto;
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
  & :where(.sheet) small,
  & :where(.runner) p,
  & :where(.sheet) summary {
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
    font:
      12px/1.7 ui-monospace,
      monospace;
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
  & :where(.columns) {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 14px;
    align-items: start;
  }
  & :where(.card) {
    background: var(--surface);
    border: 1px solid var(--line);
    padding: 18px;
    border-radius: 10px;
    overflow-wrap: anywhere;
    box-shadow: 0 2px 4px #14264204;
  }
  & :where(.row) {
    border-top: 1px solid var(--line);
    margin-top: 10px;
    padding-top: 10px;
    line-height: 1.75;
  }
  & :where(.runner) {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 16px;
  }
  & :where(.runner) .source {
    max-height: 55vh;
    background: var(--plane);
  }
  & :where(.sheet) .MuiTabs-root {
    border-bottom: 1px solid var(--line);
  }
  @media (max-width: 760px) {
    & :where(.columns) {
      grid-template-columns: minmax(0, 1fr);
    }
    & :where(.sheet) {
      padding: 12px;
      gap: 12px;
    }
    & :where(.card) {
      padding: 12px;
    }
  }
`;

export function Layout({ page, title, project, refresh, children }: LayoutProps) {
  return (
    <Frame className="workspace">
      <Sidebar {...{ page, project, refresh }} />
      <Viewport className="viewport" role="region" aria-label={title} key={page}>
        {children}
      </Viewport>
    </Frame>
  );
}

function Sidebar({ page, project, refresh }: Pick<LayoutProps, "page" | "project" | "refresh">) {
  return (
    <Rail className="rail" aria-label="Workspace">
      {pages.map(([id, label, Icon]) => (
        <Button
          key={id}
          href={`#/${id}`}
          title={label}
          aria-label={label}
          aria-current={page === id ? "page" : undefined}
        >
          <Icon fontSize="small" />
          <span>{label}</span>
        </Button>
      ))}
      <Project>
        <span title={project}>{project}</span>
        <IconButton
          size="small"
          title={`Refresh project · ${project}`}
          aria-label="Refresh project"
          onClick={refresh}
        >
          <Refresh fontSize="small" />
        </IconButton>
      </Project>
    </Rail>
  );
}
