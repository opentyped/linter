import Flow from '@mui/icons-material/AltRouteOutlined';
import Description from '@mui/icons-material/DescriptionOutlined';
import { Button, Menu, MenuItem } from '@mui/material';
import { Link } from 'react-router';

import { useMenu } from '@/_components/popup';
import { documentLink, flowPath } from '@/api/routes';

import type { View } from './model';

function Links({ label, items }: { label: 'Sources' | 'Flows'; items: Map<string, string> }) {
  const { button, menu, close } = useMenu();
  if (!items.size) return null;
  return (
    <>
      <Button size="small" color="inherit" {...button}>
        {label === 'Sources' ? <Description /> : <Flow />}
        {label} · {items.size}
      </Button>
      <Menu {...menu}>
        {[...items].map(([to, title]) => (
          <MenuItem
            key={to}
            component={Link}
            to={to}
            onClick={close}
            sx={{ maxWidth: 'min(84vw,430px)', whiteSpace: 'normal', overflowWrap: 'anywhere' }}
          >
            {title}
          </MenuItem>
        ))}
      </Menu>
    </>
  );
}

export function GraphLinks({ view }: { view: View }) {
  const documents = new Map<string, string>();
  const flows = new Map<string, string>();
  for (const claim of Object.values(view.graph.assertions)) {
    for (const { document } of claim.evidence ?? []) {
      documents.set(documentLink(document).slice(1), view.document_titles[document] ?? document);
    }
  }
  for (const { graph, flow } of view.flow_links) {
    if (!view.version && graph === view.graph_name) flows.set(flowPath(flow), flow);
  }
  return (
    <>
      <Links items={flows} label="Flows" />
      <Links items={documents} label="Sources" />
    </>
  );
}
