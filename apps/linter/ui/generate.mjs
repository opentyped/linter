import { readFile, writeFile } from "node:fs/promises";
import openapiTS, { astToString, COMMENT_HEADER } from "openapi-typescript";

const contract = JSON.parse(await readFile("openapi.json", "utf8"));
const statuses = contract["x-error-statuses"];
const kinds = contract.components.schemas.Kind.enum;
if (
  !statuses ||
  Object.keys(statuses).length !== kinds.length ||
  !kinds.every((kind) => Number.isInteger(statuses[kind]))
) {
  throw new Error("Regenerate openapi.json with an HTTP status for every error kind");
}

const types = astToString(await openapiTS(contract));
const table = JSON.stringify(statuses, null, 2);
await writeFile(
  "src/api/generated.ts",
  `${COMMENT_HEADER}${types}
export const errorStatuses = ${table} as const satisfies Record<components["schemas"]["Kind"], number>;
`,
);
