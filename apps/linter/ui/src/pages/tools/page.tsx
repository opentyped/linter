import { ToolPage, ToolStrip } from "./styles";
import { lazy, useState } from "react";
import Tab from "@mui/material/Tab";
import Tabs from "@mui/material/Tabs";
import TextField from "@mui/material/TextField";
import { Actions } from "./_components/actions";
import { Explorer, isCode, toolOrder } from "./_components/explorer";
import { scrollable, Status, type Resource } from "@/_components/status";

import type { Tool } from "@/api/http";

const Docs = lazy(async () => ({ default: (await import("@/pages/docs/page")).Docs }));

type Props = { onProjectChange: () => void };
function Workspace({ tool, onProjectChange }: Props & { tool: Tool }) {
  if (isCode(tool.name)) return <Explorer mode={tool.name} />;
  if (tool.name === "docs_templates_read") return <Docs mode="templates" />;
  if (tool.name === "docs_read") return <Docs key={tool.name} mode="read" />;
  if (tool.name === "docs_save") return <Docs key={tool.name} mode="save" />;
  return <Actions onProjectChange={onProjectChange} key={tool.name} tool={tool} />;
}

export function Tools({
  tools,
  active,
  onProjectChange,
}: Props & { tools: Resource<Tool[]>; active: string }) {
  const [query, set] = useState("");
  if (!tools.data) return <Status error={tools.error} />;
  const matches = tools.data
    .filter((t) =>
      [t.name, t.description, ...Object.keys(t.inputSchema.properties ?? {})]
        .join(" ")
        .toLowerCase()
        .includes(query.trim().toLowerCase()),
    )
    .sort((a, b) => toolOrder(a.name) - toolOrder(b.name));
  const tool = matches.find((t) => t.name === active) ?? matches[0];
  return (
    <ToolPage className={tool?.name.startsWith("docs_") ? "document-tool" : "sheet"}>
      <ToolStrip className="tool-strip">
        <TextField
          label="Filter tools"
          type="search"
          value={query}
          onChange={(e) => {
            set(e.target.value);
          }}
        />
        {tool && (
          <Tabs
            variant={scrollable}
            allowScrollButtonsMobile
            value={tool.name}
            aria-label="MCP tools"
          >
            {matches.map((t) => (
              <Tab
                key={t.name}
                label={t.name}
                value={t.name}
                href={`#/tools/${encodeURIComponent(t.name)}`}
              />
            ))}
          </Tabs>
        )}
      </ToolStrip>
      {tool ? (
        <Workspace onProjectChange={onProjectChange} tool={tool} />
      ) : (
        <p>No matching tools.</p>
      )}
    </ToolPage>
  );
}
