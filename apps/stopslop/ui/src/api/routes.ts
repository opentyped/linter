// Vite and the browser share these routes without initializing the HTTP client.
// stopslop:allow resolved -- generated from the HTTP contract before type checking
import type { paths } from './generated.ts';

export const OPENAPI = '/openapi.json' satisfies keyof paths;

export const MAP = '/map.json' satisfies keyof paths;

export const PROBLEMS = '/problems.json' satisfies keyof paths;

// Numeric workflow names and run IDs must have distinct addresses.
export const workflowsLink = '#/workflows';

export function runLink(id: number) {
  return `${workflowsLink}/runs/${id}`;
}

export const documentsPath = '/docs/documents';

export const annotationSection = 'annotations';

export const annotationsPath = '/docs/' + annotationSection;

export const templatesPath = '/docs/templates';

export const assignmentParam = 'assignment';

export const sourceRevisionParam = 'source_revision';

export function validDocumentId(id: string) {
  return id.length <= 256 && /^[\w-]+(?:\/[\w-]+)*$/.test(id);
}

export function documentLink(id: string) {
  return '#' + documentsPath + '/' + id.split('/').map(encodeURIComponent).join('/');
}

export function annotationsLink(run?: number) {
  return '#' + annotationsPath + (run ? '/runs/' + String(run) : '');
}

export function docsAddress(section: string | undefined, detail: string) {
  if (section === annotationSection) return { tab: annotationsPath, key: detail };
  if (section !== 'docs') return { tab: documentsPath, key: '' };
  const [area, ...rest] = detail.split('/');
  const key = rest.join('/');
  if (area === 'templates') return { tab: templatesPath, key };
  if (area === annotationSection) return { tab: annotationsPath, key };
  return { tab: documentsPath, key: area === 'documents' ? key : detail };
}

export function annotateLink(path: string, start: number, end: number, revision?: string) {
  const params = new URLSearchParams({ path, start_line: String(start), end_line: String(end) });
  if (revision) params.set(sourceRevisionParam, revision);
  return `${annotationsLink()}/new?${params.toString()}`;
}

export function ruleSourceLink(line: number) {
  return '#/rules/source' + (line > 0 ? '/' + String(line) : '');
}

export function layerLink(path: string) {
  return '#/layers/' + encodeURIComponent(path);
}
