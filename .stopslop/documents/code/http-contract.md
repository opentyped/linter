---
template: process
directory: '.'
dependencies:
  files:
  - apps/stopslop/src/api/error.rs
  - apps/stopslop/src/api/router.rs
  - apps/stopslop/src/api/routes.rs
  - apps/stopslop/src/api/routes/openapi.rs
  - apps/stopslop/src/cli.rs
  - apps/stopslop/tests/run/workflow.rs
  - apps/stopslop/ui/generate.mjs
  - apps/stopslop/ui/openapi.json
  - apps/stopslop/ui/package.json
  - apps/stopslop/ui/src/api/error.ts
  - apps/stopslop/ui/src/api/http.ts
reviewed:
  apps/stopslop/src/api/error.rs: 05ed34f44b70c1bd
  apps/stopslop/src/api/router.rs: 6670b0130109916a
  apps/stopslop/src/api/routes.rs: 0991ee2a933f385b
  apps/stopslop/src/api/routes/openapi.rs: 3b01d6460b25b5a3
  apps/stopslop/src/cli.rs: ad9718f069dd831c
  apps/stopslop/tests/run/workflow.rs: 8deb47d6f40d006e
  apps/stopslop/ui/generate.mjs: 4a59bab384135cc0
  apps/stopslop/ui/openapi.json: 54d922411bb2be1d
  apps/stopslop/ui/package.json: b2fdb0969e30612c
  apps/stopslop/ui/src/api/error.ts: 7a2c5f5507ed4acb
  apps/stopslop/ui/src/api/http.ts: 77526d7a44208a79
---
# What breaks when the HTTP contract changes?

## Steps

The local server builds the route list and its description together at startup. Each registered route adds its path, method and schemas to the OpenAPI document. Rust also lists the HTTP status for each error kind under `x-error-statuses`. The CLI exports the same contract. `GET /openapi.json` returns the copy built at startup.

The `stopslop-ui` package runs `generate.mjs` to produce the client types and the error status table. The two commands take different inputs.

- **`npm run contract`** — The UI generator runs `stopslop openapi` when you request a contract refresh. A refresh replaces the saved `ui/openapi.json` with the CLI output.
- **`npm run build`** — A regular build reads the saved copy, so it can still pass after a server route changes.

Neither command requests `GET /openapi.json`.

Both commands produce `ui/src/api/generated.ts`. TypeScript checks client requests against the generated paths.

When a request fails, the browser uses the error kind in a valid response. If the body is invalid, the browser uses the generated table only when the status identifies exactly one kind. Otherwise it reports `unknown`.

## Checks

- **Changed a route or an error kind?** Run `npm --prefix apps/stopslop/ui run contract` from the repository root. Inspect the JSON diff and run `npm --prefix apps/stopslop/ui run build`. Generation stops if a kind lacks an integer status.
- **Removing the HTTP endpoint?** The generator can still use the CLI. The check `published_openapi_matches_the_cli_and_server` will fail because it requests the endpoint, compares the response with the CLI and checks the saved file byte for byte.
