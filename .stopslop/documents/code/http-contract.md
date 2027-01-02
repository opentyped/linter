---
template: process
directory: '.'
dependencies:
  files:
  - apps/stopslop/src/api/error.rs
  - apps/stopslop/src/api/router.rs
  - apps/stopslop/src/api/routes.rs
  - apps/stopslop/src/api/routes/catalog.rs
  - apps/stopslop/src/api/routes/openapi.rs
  - apps/stopslop/src/api/routes/run/instructions.rs
  - apps/stopslop/src/cli.rs
  - apps/stopslop/tests/run/setup.rs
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
  apps/stopslop/src/api/routes/catalog.rs: cc330ac7d7159086
  apps/stopslop/src/api/routes/openapi.rs: 3b01d6460b25b5a3
  apps/stopslop/src/api/routes/run/instructions.rs: 367a5831603fd385
  apps/stopslop/src/cli.rs: 1add20bc81abe1be
  apps/stopslop/tests/run/setup.rs: 7918278c9c58e404
  apps/stopslop/tests/run/workflow.rs: 3e131ef058ca2660
  apps/stopslop/ui/generate.mjs: 583f9345563f5f14
  apps/stopslop/ui/openapi.json: 2a8167786cbaca40
  apps/stopslop/ui/package.json: b2fdb0969e30612c
  apps/stopslop/ui/src/api/error.ts: 7a2c5f5507ed4acb
  apps/stopslop/ui/src/api/http.ts: b7b6b9665fc9d491
---
# What breaks when the HTTP contract changes?

## Steps

The local server builds the route list and its description together at startup. Each registered route adds its path, method and schemas to the OpenAPI document. Rust also lists the HTTP status for each error kind under `x-error-statuses`. `stopslop openapi` always writes the same contract as formatted JSON, even without `--json`. `GET /openapi.json` returns the copy built at startup.

The `stopslop-ui` package runs `generate.mjs` to produce the client types, error status table and skill domains. The two commands take different inputs.

- **`npm run contract`** — The UI generator runs `stopslop openapi` when you request a contract refresh. A refresh replaces the saved `ui/openapi.json` with the CLI output.
- **`npm run build`** — A regular build reads the saved copy, so it can still pass after a server route changes.

Neither command requests `GET /openapi.json`.

Both commands produce `ui/src/api/generated.ts`. TypeScript checks client requests against the generated paths.

When a request fails, the browser uses the error kind in a valid response. If the body is invalid, the browser uses the generated table only when the status identifies exactly one kind. Otherwise it reports `unknown`.

## Checks

- **Changed a tool description?** Compare the CLI’s OpenAPI output, the running server’s `/openapi.json` and the UI’s `openapi.json`. For `code_expand`, check both places the request is described. Regenerate the UI contract if it has drifted.

- **Changed output paging?** Read a Markdown report beginning with a brace. The response identifies text even when the answer looks like JSON. Try a saved run with structured data too. Regenerate the UI contract and check both renderings.

- Compare the editor’s lead review link with `bindings.lead_review` in `GET /api/catalog`. A workflow offers **Review** when its ID appears in `bindings.review`. Saving a project definition sends only its editable fields.

- **Changed agent instructions?** Preview `GET /api/assignments/{assignment}/instructions` and check that the group stays ready. After the claim, compare `markdown` byte for byte with `workflow_claim` and the current `workflow_brief`. Check the stage preview again after submission. The saved position should still show the same text. For an unclaimed task with outputs, check that `output_guide` describes the expected fields and `markdown` is absent.

- **Changed a skill field?** Refresh the contract. The generator reads the allowed domains from the enum on `Skill.tags.items`. Compare the generated `skillDomains` choices with the MCP search and save schemas. Open an older skill with no tags. Edit the title of a skill with two tags and verify both survive.
- **Changed a workflow route?** Send a valid body naming a different run, output or assignment. Expect HTTP 400 and `invalid_argument` on that field before the command runs. Assignment IDs compare as text. Path `017` and body `17` must fail.
- **Changed error handling?** Check that the shared error package supplies the status, `kind` and a short public `message`. Preserve any `reason`, validation errors in `details.fields` and extra key-value pairs in `details.metadata`. Keep the original cause on the server.
- **Changed a route or an error kind?** Run `npm --prefix apps/stopslop/ui run contract` from the repository root. Inspect the JSON diff and run `npm --prefix apps/stopslop/ui run build`. Generation stops if a kind lacks an integer status.
- **Removing the HTTP endpoint?** The generator can still use the CLI. The check `published_openapi_matches_the_cli_and_server` will fail because it requests the endpoint, compares the response with the CLI and checks the saved file byte for byte.
