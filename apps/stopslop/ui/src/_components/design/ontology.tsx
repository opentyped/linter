import SchemaIcon from '@mui/icons-material/SchemaOutlined';
import { Button } from '@mui/material';
import { Link } from 'react-router';

import { ontologyPath } from '@/api/routes';

export function validName(name: string) {
  return /^[a-zA-Z0-9][a-zA-Z0-9 _-]{0,63}$/.test(name);
}

export function normalized(name: string) {
  return name.trim().replace(/\s+/g, ' ').toLowerCase();
}

export function ontologyName(name: string) {
  if (name === 'ui') return 'UI';
  return name.slice(0, 1).toUpperCase() + name.slice(1).replaceAll(/[-_/]/g, ' ');
}

export function OntologyLink({ name }: { name?: string }) {
  if (!name) return null;
  return (
    <Button
      component={Link}
      to={ontologyPath(name)}
      startIcon={<SchemaIcon />}
      size="small"
      sx={{ whiteSpace: 'nowrap' }}
    >
      {ontologyName(name)} ontology
    </Button>
  );
}
