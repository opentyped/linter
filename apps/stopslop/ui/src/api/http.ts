// stopslop:allow-file once -- openapi-fetch checks the server route literals against generated paths
import createClient from 'openapi-fetch';

import { ApiError } from './error';
// stopslop:allow resolved -- npm generates these declarations from openapi.json before tsc
import type { components, operations, paths } from './generated';
import { MAP, PROBLEMS } from './routes';

export { ApiError };

export type Schema = components['schemas'];

export type Kind = operations['deleteCatalogItem']['parameters']['path']['kind'];

export type Tool = Schema['Tool'];

export type Annotation = Schema['Annotation'];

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

export const getMap = (signal: AbortSignal) => responseBody(client.GET(MAP, { signal }));

export function getProblems(signal: AbortSignal, reuse: boolean) {
  const headers = { 'Cache-Control': reuse ? 'max-age=60' : 'no-cache' };
  return responseBody(client.GET(PROBLEMS, { signal, headers }));
}

export function listLogs(signal: AbortSignal, before?: number) {
  return before === undefined
    ? responseBody(client.GET('/api/logs', { signal }))
    : responseBody(
        client.GET('/api/logs/before/{id}', { signal, params: { path: { id: before } } }),
      );
}

export const getArchitecture = (signal: AbortSignal) =>
  responseBody(client.GET('/api/architecture', { signal }));

export const listTools = (signal: AbortSignal) =>
  responseBody(client.GET('/api/tools', { signal }));

export const getCatalog = () => responseBody(client.GET('/api/catalog'));

export const listRuns = () => responseBody(client.GET('/api/runs'));

export const getRun = (id: number) =>
  responseBody(client.GET('/api/runs/{id}', { params: { path: { id } } }));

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

export const startRun = (body: Schema['Start']) =>
  responseBody(client.POST('/api/run/start', { body }));

export const markRun = (body: Schema['Mark']) =>
  responseBody(client.POST('/api/run/mark', { body }));

export const applyRun = (body: Schema['Apply']) =>
  responseBody(client.POST('/api/run/apply', { body }));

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
