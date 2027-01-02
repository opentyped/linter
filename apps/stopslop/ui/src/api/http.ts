// stopslop:allow-file once -- openapi-fetch checks the server route literals against generated paths
import createClient from 'openapi-fetch';

import { ApiError } from './error';
// stopslop:allow resolved -- npm generates these declarations from openapi.json before tsc
import type { components, operations, paths } from './generated';
import { MAP, PROBLEMS } from './routes';

export { ApiError };

export type Schema = components['schemas'];

export type KnowledgeView = Schema['KnowledgeReadResponse'];

export type KnowledgeReceipt = Schema['KnowledgeReceipt'];

export type FlowLibrary = Schema['FlowReadResponse'];

export type KnowledgeEntity = Schema['KnowledgeEntity'];

export type EntityType = Schema['EntityType'];

export type OntologyRelation = Schema['OntologyRelation'];

export type OntologyDisplay = Schema['OntologyDisplay'];

export type OntologyRows = Schema['OntologyRows'];

export type OntologyLink = Schema['OntologyLink'];

export type KnowledgeTarget = Schema['KnowledgeTarget'];

export type KnowledgeEdit = Schema['KnowledgeEdit'];

export type CodeReference = Schema['CodeReference'];

export type Kind = operations['deleteCatalogItem']['parameters']['path']['kind'];

export type Tool = Schema['Tool'];

export type Annotation = Schema['Annotation'];

export type TemplateComparison = Schema['TemplateComparison'];

export type Consolidation = Schema['Consolidate'];

export type WorkflowPage = Schema['WorkflowPage'];

export type OutputRequest = Schema['ReadOutput'];

export type AnnotationInput = Schema['AnnotationInput'];

const client = createClient<paths>();
client.use({
  onRequest({ request }) {
    if (request.method === 'GET') return new Request(request, { cache: 'no-store' });
    request.headers.set('content-type', 'application/json; charset=utf-8');
  },
});

async function responseBody<T>(
  pending: Promise<{ data?: T; error?: Schema['Error']; response: Response }>,
): Promise<T> {
  const { data, error, response } = await pending;
  if (!response.ok) throw new ApiError(error, response.status);
  if (data === undefined || data === null)
    throw new Error('The server returned an empty response.');
  return data;
}

export const getKnowledge = (
  signal: AbortSignal,
  query: operations['getKnowledge']['parameters']['query'],
): Promise<KnowledgeView> =>
  responseBody(client.GET('/api/knowledge', { signal, params: { query } }));

export const manageGraph = (body: Schema['GraphRequest']): Promise<Schema['GraphResult']> =>
  responseBody(client.POST('/api/knowledge', { body }));

export const getFlows = (signal: AbortSignal, name?: string): Promise<FlowLibrary> =>
  responseBody(client.GET('/api/flows', { signal, params: { query: { name } } }));

export const saveOntology = (body: Schema['OntologyEdit']): Promise<KnowledgeReceipt> =>
  responseBody(client.POST('/api/knowledge/ontologies', { body }));

export const saveDesignNote = (body: Schema['DesignNoteEdit']): Promise<KnowledgeReceipt> =>
  responseBody(client.POST('/api/knowledge/notes', { body }));

export const updateKnowledge = (body: KnowledgeEdit) =>
  responseBody(client.PATCH('/api/knowledge', { body }));

export const runFlow = (name: string, body: Schema['Simulation']): Promise<Schema['FlowTrace']> =>
  responseBody(client.POST('/api/flows/{name}/runs', { params: { path: { name } }, body }));

export const getMap = (signal: AbortSignal) => responseBody(client.GET(MAP, { signal }));

export function getProblems(signal: AbortSignal, reuse: boolean) {
  const headers = { 'Cache-Control': reuse ? 'max-age=60' : 'no-cache' };
  return responseBody(client.GET(PROBLEMS, { signal, headers }));
}

export const listLogs = (
  signal: AbortSignal,
  query: operations['listLogs']['parameters']['query'] = {},
): Promise<Schema['LogsListResponse']> =>
  responseBody(client.GET('/api/logs', { signal, params: { query } }));

export const getArchitecture = (signal: AbortSignal) =>
  responseBody(client.GET('/api/architecture', { signal }));

export const listTools = (signal: AbortSignal) =>
  responseBody(client.GET('/api/tools', { signal }));

export const getCatalog = () => responseBody(client.GET('/api/catalog'));

export const getCatalogComparison = (
  kind: Kind,
  id: string,
): Promise<Schema['CatalogComparison']> =>
  responseBody(client.GET('/api/catalog/{kind}/{id}', { params: { path: { kind, id } } }));

export const saveCatalogItem = (
  kind: Kind,
  body: Schema['CatalogPutRequest'],
): Promise<Schema['CatalogPutResponse']> =>
  responseBody(
    client.PUT('/api/catalog/{kind}/{id}', {
      params: { path: { kind, id: body.id } },
      body,
    }),
  );

export async function deleteCatalogItem(kind: Kind, id: string) {
  await responseBody(
    client.DELETE('/api/catalog/{kind}/{id}', {
      params: { path: { kind, id } },
      body: {},
    }),
  );
}

export const previewStage = (body: Schema['WorkflowPreviewRequest'], signal: AbortSignal) =>
  responseBody(client.POST('/api/workflow-previews', { body, signal }));

export const listRuns = (): Promise<Schema['RunSummary'][]> =>
  responseBody(client.GET('/api/runs'));

export const getRun = (id: number): Promise<Schema['Run']> =>
  responseBody(client.GET('/api/runs/{id}', { params: { path: { id } } }));

export const cancelRun = (id: number): Promise<Schema['Run']> =>
  responseBody(client.DELETE('/api/runs/{id}', { params: { path: { id } } }));

export const previewRun = (id: number, stage: string): Promise<Schema['StagePreview']> =>
  responseBody(client.GET('/api/runs/{id}/previews/{stage}', { params: { path: { id, stage } } }));

export const assignmentInstructions = (assignment: string) =>
  responseBody(
    client.GET('/api/assignments/{assignment}/instructions', { params: { path: { assignment } } }),
  );

export const runBrief = (assignment: string): Promise<Schema['Brief']> =>
  responseBody(
    client.GET('/api/assignments/{assignment}/brief', { params: { path: { assignment } } }),
  );

export const claimRun = (body: Schema['Claim']): Promise<Schema['Brief']> =>
  responseBody(
    client.POST('/api/assignments/{assignment}/claims', {
      params: { path: { assignment: body.assignment } },
      body,
    }),
  );

export const submitRun = (body: Schema['Submit']): Promise<Schema['Run']> =>
  responseBody(
    client.POST('/api/assignments/{assignment}/submissions', {
      params: { path: { assignment: body.assignment } },
      body,
    }),
  );

export const consolidateRun = (body: Consolidation): Promise<Schema['Run']> =>
  responseBody(
    client.POST('/api/assignments/{assignment}/consolidations', {
      params: { path: { assignment: body.assignment } },
      body,
    }),
  );

export const approveRun = (body: Schema['Approve']): Promise<Schema['Run']> =>
  responseBody(
    client.POST('/api/assignments/{assignment}/approvals', {
      params: { path: { assignment: body.assignment } },
      body,
    }),
  );

export const applyRun = (body: Schema['Apply']): Promise<Schema['Run']> =>
  responseBody(
    client.POST('/api/runs/{id}/applications', { params: { path: { id: body.run } }, body }),
  );

export const runDiff = (body: Schema['Changes']): Promise<WorkflowPage> =>
  responseBody(client.POST('/api/runs/{id}/diffs', { params: { path: { id: body.run } }, body }));

export const runOutput = (body: OutputRequest): Promise<WorkflowPage> =>
  responseBody(
    client.POST('/api/outputs/{id}/pages', { params: { path: { id: body.output } }, body }),
  );

export const catalogSave = 'catalog_save';

export const listAnnotations = (signal: AbortSignal) =>
  responseBody(client.GET('/api/annotations', { signal }));

export const unavailableTargets = 'unavailable';

export const listUnavailable = (signal: AbortSignal) =>
  responseBody(
    client.GET('/api/annotations', {
      signal,
      params: { query: { availability: unavailableTargets } },
    }),
  );

export const getAnnotationTarget = (
  path: string,
  scope: 'file' | 'directory',
  signal: AbortSignal,
) => responseBody(client.POST('/api/annotation-targets', { body: { path, scope }, signal }));

export const createAnnotation = (body: AnnotationInput) =>
  responseBody(client.POST('/api/annotations', { body }));

export const putAnnotation = (id: number, body: AnnotationInput) =>
  responseBody(
    client.PUT('/api/annotations/{id}', { params: { path: { id } }, body: { ...body, id } }),
  );

export const deleteAnnotation = ({ id, revision }: Annotation) =>
  responseBody(
    client.DELETE('/api/annotations/{id}', { params: { path: { id } }, body: { revision } }),
  );

export const listDocs = () => responseBody(client.GET('/api/docs'));

export const listTemplates = (signal: AbortSignal) =>
  responseBody(client.GET('/api/templates', { signal }));

export const createTemplate = (
  body: Schema['TemplatesCreateRequest'],
): Promise<Schema['TemplatesCreateResponse']> =>
  responseBody(client.POST('/api/templates', { body }));

export const getTemplateComparison = (id: string, signal: AbortSignal) =>
  responseBody(client.GET('/api/templates/{id}', { params: { path: { id } }, signal }));

export const putTemplate = (body: Schema['EditTemplate']) =>
  responseBody(
    client.PUT('/api/templates/{id}', { params: { path: { id: body.template.id } }, body }),
  );

export const deleteTemplate = ({ current, revision }: TemplateComparison) =>
  responseBody(
    client.DELETE('/api/templates/{id}', {
      params: { path: { id: current.id } },
      body: { revision },
    }),
  );

export const getDescription = (name: string, signal: AbortSignal) =>
  responseBody(client.GET('/api/descriptions/{name}', { params: { path: { name } }, signal }));

export const getDoc = (id: string) =>
  responseBody(client.GET('/api/docs/{id}', { params: { path: { id } } }));

export const putDoc = (body: Schema['DocsPutRequest']) =>
  responseBody(client.PUT('/api/docs/{id}', { params: { path: { id: body.id } }, body }));

export async function rawTool(name: string, body: Record<string, unknown>, signal?: AbortSignal) {
  const { result } = await responseBody(
    client.POST('/api/tools/{name}', { params: { path: { name } }, body, signal }),
  );
  return result;
}

export const createSelection = (body: Schema['SelectionRequest'], signal?: AbortSignal) =>
  responseBody(client.POST('/api/selections', { body, signal }));
