import Chevron from '@mui/icons-material/ChevronRight';
import Button from '@mui/material/Button';
import TextField from '@mui/material/TextField';
import { lazy, useEffect, useId, useRef, useState } from 'react';
import { Link, useSearchParams } from 'react-router';

import { Loading, progress } from '@/_components/loading';
import { Status } from '@/_components/status';
import { isCode, toolOrder } from '@/api/code';
import type { Tool } from '@/api/http';
import { assignmentParam } from '@/api/routes';
import { toolGroup, toolGroups, toolLabel } from '@/api/tools';
import { useRoute } from '@/route';
import type { Resource } from '@/store/app';

import { accepts, isWorkflow, workflowOrder } from './_components/actions/model';
import { Checkout, ToolGroup, ToolPage } from './styles';

const Annotations = lazy(() => import('@/pages/annotations/page'));
const Docs = lazy(async () => ({ default: (await import('@/pages/docs/page')).Docs }));
const Explorer = lazy(async () => ({ default: (await import('./_components/explorer')).Explorer }));
const Actions = lazy(async () => ({ default: (await import('./_components/actions')).Actions }));

function webTools(tools: Tool[] = []) {
  return tools
    .filter(({ name }) => name !== 'workflow_start')
    .sort((a, b) => toolOrder(a.name) - toolOrder(b.name));
}

export function selectedTool(tools: Tool[] | undefined, active: string) {
  const available = webTools(tools);
  return available.find((tool) => tool.name === active) ?? available[0];
}

export type ToolList = Resource<Tool[]> & { request: () => void };

type MenuProps = { tools: ToolList; active?: string };

function supportsCheckout(tool: Tool) {
  return !isWorkflow(tool.name) && accepts(tool, assignmentParam);
}

function toolPath(tool: Tool, assignment?: string) {
  const path = '/tools/' + encodeURIComponent(tool.name);
  return assignment && supportsCheckout(tool)
    ? path + '?' + new URLSearchParams({ assignment }).toString()
    : path;
}

export function ToolNavigation({ tools, active }: MenuProps) {
  const { session } = useRoute();
  const [params] = useSearchParams();
  const assignment = active ? params.get(assignmentParam)?.trim() : undefined;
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
  const sections = Map.groupBy(webTools(tools.data), ({ name }) => toolGroup(name));
  const order: readonly string[] = workflowOrder;
  sections.get(toolGroups.workflow)?.sort((a, b) => order.indexOf(a.name) - order.indexOf(b.name));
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
          {sections.get(group)?.map((tool) => (
            <Button
              key={tool.name}
              component={Link}
              to={toolPath(tool, assignment)}
              title={tool.name}
              aria-current={active === tool.name ? 'page' : undefined}
            >
              {toolLabel(tool.name)}
            </Button>
          ))}
        </div>
      </ToolGroup>
    );
  });
}

type Props = { onProjectChange: () => void };

function Workspace({
  tool,
  onProjectChange,
  assignment,
}: Props & { tool: Tool; assignment?: string }) {
  if (accepts(tool, 'directory')) return <Actions {...{ tool, onProjectChange, assignment }} />;
  if (isCode(tool.name))
    return <Explorer key={tool.name} mode={tool.name} assignment={assignment} />;
  if (assignment) return <Actions {...{ tool, onProjectChange, assignment }} />;
  if (tool.name === 'annotations_read') return <Annotations key={tool.name} mode="read" />;
  if (tool.name === 'annotations_save') return <Annotations key={tool.name} mode="save" />;
  if (tool.name === 'annotations_delete') return <Annotations key={tool.name} mode="delete" />;
  if (tool.name.startsWith('docs_templates_')) return <Docs mode="templates" />;
  if (tool.name === 'docs_read') return <Docs key={tool.name} mode="read" />;
  if (tool.name === 'docs_save') return <Docs key={tool.name} mode="save" />;
  return <Actions onProjectChange={onProjectChange} key={tool.name} tool={tool} />;
}

function CheckoutPicker({ assignment }: { assignment?: string }) {
  const [, setParams] = useSearchParams();
  const [id, edit] = useState('');
  return (
    <Checkout>
      {assignment ? (
        <>
          <strong>Assignment checkout · {assignment}</strong>
          <Button
            onClick={() => {
              setParams({});
            }}
          >
            Use project
          </Button>
        </>
      ) : (
        <details>
          <summary>Project checkout · Switch to assignment</summary>
          <form
            onSubmit={(event) => {
              event.preventDefault();
              if (id.trim()) setParams({ assignment: id.trim() });
            }}
          >
            <TextField
              size="small"
              required
              label="Claimed assignment ID"
              value={id}
              onChange={(event) => {
                edit(event.target.value);
              }}
            />
            <Button type="submit" disabled={!id.trim()}>
              Use assignment
            </Button>
          </form>
        </details>
      )}
    </Checkout>
  );
}

export function Tools({
  tools,
  active,
  onProjectChange,
}: Props & { tools: ToolList; active: string }) {
  const [params] = useSearchParams();
  if (!tools.data)
    return <Status error={tools.error} label={progress.tools} retry={tools.request} />;
  const tool = selectedTool(tools.data, active);
  if (!tool) return <p className="sheet">No tools available.</p>;
  const scoped = supportsCheckout(tool);
  const id = params.get(assignmentParam)?.trim();
  const assignment = scoped && id ? id : undefined;
  const library =
    !assignment &&
    !accepts(tool, 'directory') &&
    /^(?:docs_(?:templates_(?:read|create)|read|save)|annotations_(?:read|save|delete))$/.test(
      tool.name,
    );
  return (
    <ToolPage
      key={tool.name + '/' + (assignment ?? '')}
      className={library ? 'document-tool' : 'sheet'}
    >
      {scoped && <CheckoutPicker assignment={assignment} />}
      <Workspace assignment={assignment} onProjectChange={onProjectChange} tool={tool} />
    </ToolPage>
  );
}
