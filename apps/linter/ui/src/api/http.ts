// linter:allow-file once -- openapi-fetch checks the server route literals against generated paths
import createClient from "openapi-fetch";
import { ApiError } from "./error";
// linter:allow resolved -- npm generates these declarations from openapi.json before tsc
import type { components, operations, paths } from "./generated";

export { ApiError };
export type Schema = components["schemas"];
export type Kind = operations["deleteCatalogItem"]["parameters"]["path"]["kind"];
export type Tool = Schema["Tool"];

const client = createClient<paths>();
client.use({
  onRequest({ request }) {
    if (request.method === "GET") return new Request(request, { cache: "no-store" });
    request.headers.set("content-type", "application/json; charset=utf-8");
  },
});

async function responseBody<T>(
  pending: Promise<{ data?: T; error?: Schema["Error"]; response: Response }>,
): Promise<T> {
  const { data, error, response } = await pending;
  if (!response.ok) throw new ApiError(error, response.status);
  if (data === undefined) throw new Error("Expected a JSON response");
  return data;
}

export const OPENAPI = "/openapi.json" satisfies keyof paths;
export const MAP = "/map.json";
export const PROBLEMS = "/problems.json";
// openapi-fetch's Readable widens each tie tuple to (number | boolean)[].
export const getMap = () => responseBody(client.GET(MAP)) as Promise<Schema["Map"]>;
export const getProblems = () => responseBody(client.GET(PROBLEMS));
export const getArchitecture = () => responseBody(client.GET("/api/architecture"));
export const listTools = () => responseBody(client.GET("/api/tools"));
export const getCatalog = () => responseBody(client.GET("/api/catalog"));

export const listRuns = () => responseBody(client.GET("/api/runs"));
export const getRun = (id: number) =>
  responseBody(client.GET("/api/runs/{id}", { params: { path: { id } } }));

export const saveCatalogItem = (
  kind: Kind,
  body: Schema["CatalogPutRequest"],
): Promise<Schema["CatalogPutResponse"]> =>
  responseBody(
    client.PUT("/api/catalog/{kind}/{id}", {
      params: { path: { kind, id: body.id } },
      body,
    }),
  );

export async function deleteCatalogItem(kind: Kind, id: string) {
  await responseBody(
    client.DELETE("/api/catalog/{kind}/{id}", {
      params: { path: { kind, id } },
      body: {},
    }),
  );
}

export const startRun = (body: Schema["Start"]) =>
  responseBody(client.POST("/api/run/start", { body }));
export const markRun = (body: Schema["Mark"]) =>
  responseBody(client.POST("/api/run/mark", { body }));
export const applyRun = (body: Schema["Apply"]) =>
  responseBody(client.POST("/api/run/apply", { body }));

export const catalogSave = "catalog_save";
export const listDocs = () => responseBody(client.GET("/api/docs"));
export const listTemplates = () => responseBody(client.GET("/api/templates"));
export const getDoc = (id: string) =>
  responseBody(client.GET("/api/docs/{id}", { params: { path: { id } } }));
export const putDoc = (body: Schema["DocsPutRequest"]) =>
  responseBody(client.PUT("/api/docs/{id}", { params: { path: { id: body.id } }, body }));

export async function rawTool(name: string, body: Record<string, unknown>) {
  const { result } = await responseBody(
    client.POST("/api/tools/{name}", { params: { path: { name } }, body }),
  );
  return result;
}

export const createSelection = (body: Schema["SelectionRequest"]) =>
  responseBody(client.POST("/api/selections", { body }));
