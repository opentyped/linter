import Chevron from '@mui/icons-material/ChevronRight';
import Button from '@mui/material/Button';
import { lazy, useEffect, useId, useRef, useState } from 'react';
import { Link } from 'react-router';

import { Loading, progress } from '@/_components/loading';
import { Status } from '@/_components/status';
import { isCode, toolOrder } from '@/api/code';
import type { Tool } from '@/api/http';
import { toolGroup, toolGroups, toolLabel } from '@/api/tools';
import { useRoute } from '@/route';
import type { Resource } from '@/store/app';

import { ToolGroup, ToolPage } from './styles';

const Annotations = lazy(() => import('@/pages/annotations/page'));
const Docs = lazy(async () => ({ default: (await import('@/pages/docs/page')).Docs }));
const Explorer = lazy(async () => ({ default: (await import('./_components/explorer')).Explorer }));
const Actions = lazy(async () => ({ default: (await import('./_components/actions')).Actions }));

export function selectedTool(tools: Tool[] | undefined, active: string) {
  return tools?.find((tool) => tool.name === active) ?? ordered(tools ?? [])[0];
}

function ordered(tools: Tool[]) {
  return tools.toSorted((a, b) => toolOrder(a.name) - toolOrder(b.name));
}

export type ToolList = Resource<Tool[]> & { request: () => void };

type MenuProps = { tools: ToolList; active?: string };

export function ToolNavigation({ tools, active }: MenuProps) {
  const { session } = useRoute();
  const [choice, choose] = useState<{ session: string; group?: string }>();
  // Internal selections keep the menu open. Back and Forward reveal the destination's group.
  if (choice && choice.session !== session) choose(undefined);
  const current = active && toolGroup(active);
  const expanded = choice ? choice.group : current;
  const panel = useRef<HTMLDivElement>(null);
  const id = useId();
  useEffect(() => {
    panel.current?.scrollIntoView({ block: 'nearest' });
  }, [expanded, tools.data]);
  const sections = Map.groupBy(ordered(tools.data ?? []), ({ name }) => toolGroup(name));
  const names = tools.data ? Array.from(sections.keys()) : Object.values(toolGroups);
  if (!names.length) return <small>No tools available.</small>;
  return names.map((group) => {
    const open = group === expanded;
    return (
      <ToolGroup key={group}>
        <Button
          aria-label={'Tools for ' + group.toLowerCase()}
          aria-expanded={open}
          aria-controls={id + group}
          data-active={current === group}
          onClick={() => {
            if (!open && !tools.data && !tools.error) tools.request();
            choose({ session, group: open ? undefined : group });
          }}
        >
          <Chevron />
          {group}
        </Button>
        <div id={id + group} hidden={!open} ref={open ? panel : undefined}>
          {open &&
            !tools.data &&
            (tools.error ? (
              <Button onClick={tools.request}>Retry loading tools</Button>
            ) : (
              <Loading label={progress.tools} inline />
            ))}
          {sections.get(group)?.map(({ name }) => (
            <Button
              key={name}
              component={Link}
              to={'/tools/' + encodeURIComponent(name)}
              title={name}
              aria-current={active === name ? 'page' : undefined}
            >
              {toolLabel(name)}
            </Button>
          ))}
        </div>
      </ToolGroup>
    );
  });
}

type Props = { onProjectChange: () => void };

function Workspace({ tool, onProjectChange }: Props & { tool: Tool }) {
  if (isCode(tool.name)) return <Explorer key={tool.name} mode={tool.name} />;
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
}: Props & { tools: ToolList; active: string }) {
  if (!tools.data)
    return <Status error={tools.error} label={progress.tools} retry={tools.request} />;
  const tool = selectedTool(tools.data, active);
  if (!tool) return <p className="sheet">No tools available.</p>;
  const library =
    /^(?:docs_(?:templates_(?:read|create)|read|save)|annotations_(?:read|save|delete))$/.test(
      tool.name,
    );
  return (
    <ToolPage className={library ? 'document-tool' : 'sheet'}>
      <Workspace onProjectChange={onProjectChange} tool={tool} />
    </ToolPage>
  );
}
