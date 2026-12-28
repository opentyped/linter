import Tab from '@mui/material/Tab';
import Tabs from '@mui/material/Tabs';
import TextField from '@mui/material/TextField';
import { lazy, useContext, useState } from 'react';
import { Link, type Location, useLocation } from 'react-router';

import { progress } from '@/_components/loading';
import { scrollable, Status } from '@/_components/status';
import type { Tool } from '@/api/http';
import { Navigation } from '@/route';
import type { Resource } from '@/store/app';

import { Actions } from './_components/actions';
import { Explorer, isCode, toolOrder } from './_components/explorer';
import { ToolPage, ToolStrip } from './styles';

const Annotations = lazy(() => import('@/pages/annotations/page'));
const Docs = lazy(async () => ({ default: (await import('@/pages/docs/page')).Docs }));

type Props = { onProjectChange: () => void };

function Workspace({ tool, onProjectChange }: Props & { tool: Tool }) {
  if (isCode(tool.name)) return <Explorer mode={tool.name} />;
  if (tool.name === 'annotations_read') return <Annotations key={tool.name} mode="read" />;
  if (tool.name === 'annotations_save') return <Annotations key={tool.name} mode="save" />;
  if (tool.name === 'annotations_delete') return <Annotations key={tool.name} mode="delete" />;
  if (tool.name === 'docs_templates_read' || tool.name === 'docs_templates_create')
    return <Docs mode="templates" />;
  if (tool.name === 'docs_read') return <Docs key={tool.name} mode="read" />;
  if (tool.name === 'docs_save') return <Docs key={tool.name} mode="save" />;
  return <Actions onProjectChange={onProjectChange} key={tool.name} tool={tool} />;
}

export function Tools({
  tools,
  active,
  onProjectChange,
}: Props & { tools: Resource<Tool[]>; active: string }) {
  const [query, set] = useState('');
  const location = useLocation();
  const navigation = useContext(Navigation);
  const [pinned, pin] = useState<{ location: Location; tool: Tool }>();
  if (!tools.data)
    return <Status error={tools.error} label={progress.tools} retry={onProjectChange} />;
  const matches = tools.data
    .filter((t) =>
      [t.name, t.description, ...Object.keys(t.inputSchema.properties ?? {})]
        .join(' ')
        .toLowerCase()
        .includes(query.trim().toLowerCase()),
    )
    .sort((a, b) => toolOrder(a.name) - toolOrder(b.name));
  // The first match can own the draft even when the URL names another tool.
  const pinnedTool = pinned?.location === location ? pinned.tool : undefined;
  if (pinnedTool && !matches.some((t) => t.name === pinnedTool.name)) matches.unshift(pinnedTool);
  const tool = pinnedTool ?? matches.find((t) => t.name === active) ?? matches[0];
  return (
    <ToolPage
      className={tool && /^(?:docs|annotations)_/.test(tool.name) ? 'document-tool' : 'sheet'}
    >
      <ToolStrip className="tool-strip">
        <TextField
          label="Filter tools"
          type="search"
          value={query}
          onChange={(e) => {
            pin(navigation?.active.current && tool ? { location, tool } : undefined);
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
                component={Link}
                to={`/tools/${encodeURIComponent(t.name)}`}
                onClick={(event) => {
                  if (event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
                  if (t.name === tool.name && (pinnedTool || navigation?.active.current))
                    event.preventDefault();
                }}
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
