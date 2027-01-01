---
template: process
directory: '.'
dependencies:
  files:
  - .github/workflows/ci.yml
  - .github/workflows/release.yml
  - .stopslop/stopslop.spec
  - Cargo.toml
  - apps/stopslop/ui/package.json
  - apps/stopslop/vscode/package.json
  - schema.sql
reviewed:
  .github/workflows/ci.yml: 20e22739546219d0
  .github/workflows/release.yml: 33418b3fcff36b60
  .stopslop/stopslop.spec: 70995cf826a53ec7
  Cargo.toml: ebfd93d842bb0418
  apps/stopslop/ui/package.json: b2fdb0969e30612c
  apps/stopslop/vscode/package.json: bb5c9b1acd5d1433
  schema.sql: e399f0eac1267fdf
---
# Changing Stopslop

## Steps

Start with the Goal and the caller's expected result. Identify the smallest owner. Parsing reads source and manifests. Indexing links code references. Knowledge connects requirements and procedures to their implementations. Linting checks the architecture. Workflows guide agents. An earlier domain cannot import a later one. Keep reusable, product-independent operations in `packages/`.

- Give each type a real call and a nearby operation owned elsewhere. Every struct has fields. Inspect private functions with one direct call and four or more arguments for misplaced responsibility.
- Generate the TypeScript client from OpenAPI. Keep CLI, MCP and UI behavior aligned. A resource owns its request, validation, handler and reply. Each `Reply<T>` documents a success. Match each 2xx body to `T`, including lists and optionality. On type errors name the public top-level field without revealing nested keys or values.
- Keep HTTP calls in `src/api/`, routes in `src/route.ts` and screen controls in `src/pages/<name>/_components/`. Put shared controls in `src/_components/`. Keep unsaved drafts when a user cancels navigation, including notes on graph nodes and flow steps. Keep each entity’s identity across views. Link directly to the selected node in its graph. Each flow step leads back to its own node. Show ordered stages as a list that works with a keyboard and on small screens.
- Before writing an adapter, exercise an available library against real cases. For Git changes, verify the staged index stays byte-identical and a missing index stays absent.
- Preserve project language definitions on upgrade. Pin remote modules by SHA-256. Keep Wasmtime and WASI compatible across grammars, packs and rules. Rules have read-only project access, no network and no inherited environment. External programs run outside that sandbox. Reject unknown settings.
- Base findings on syntax, manifests or the spec. Record a possible reference separately when its target is uncertain. Try adding and removing a feature. Its contracts should go with it. Shared data and other consumers must still work.
- Keep authored resources under `.stopslop/`. Keep one YAML file for each project ontology in `ontologies/`, each graph in `kg/` and each flow in `flows/`. Link a flow step to an entity by graph name and entity name. Graph revisions are compressed snapshots under `kg/`. The Database vocabulary ships in `domain/knowledge/ontologies/`. Workflow definitions ship in `domain/workflows/workflow/`. Keep the disposable database schema in `schema.sql`. Check both a fresh database and an older one with saved runs. Project definitions and documents must also load without local state.

## Checks

1. Run `cargo modules --locked` in the main checkout. Nested worktrees reuse ignored WASM builds. Rebuild after changing rules or package readers. Test each rule against a passing and a failing example. Inspect gaps separately.
2. In `apps/stopslop/ui` run `npm ci`, `npm run contract` after API or version changes, then `npm run check` and `npm run build`. Retain generated contracts. Run `cargo apps` to embed the UI.
3. Run `cargo test --workspace --locked`. Exercise a public operation on disposable data. Verify a failed write preserves the previous result. In `apps/stopslop/vscode` run `npm ci && npm run check && npm run package`.
4. Verify the locked spec on a clean checkout. Link package documents to their source folders. Store maintained Markdown in `.stopslop/documents/`. Outside it, keep only the root and example READMEs, each up to 4096 bytes.
5. Set the workspace version, refresh `Cargo.lock` and match the MCP plugin manifest. Run `npm run contract` in `apps/stopslop/ui`. Wait for CI and the release build on the same main commit before pushing the matching `v` tag. Version the VS Code extension separately. Before promotion install the CI artifacts in an empty home, open the UI and add several languages to a blank spec. A failed platform check blocks promotion.