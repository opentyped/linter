---
template: process
directory: '.'
dependencies:
  files:
  - action.yml
  - apps/mcp/Cargo.toml
  - apps/mcp/src/main.rs
  - apps/mcp/src/reply.rs
  - apps/mcp/src/server.rs
  - apps/mcp/src/ui.rs
  - apps/stopslop/Cargo.toml
  - apps/stopslop/build.rs
  - apps/stopslop/src/api/assets.rs
  - apps/stopslop/src/api/routes.rs
  - apps/stopslop/src/api/routes/architecture.rs
  - apps/stopslop/src/api/routes/map.rs
  - apps/stopslop/src/api/routes/run/instructions.rs
  - apps/stopslop/src/api/routes/tools.rs
  - apps/stopslop/src/api/server.rs
  - apps/stopslop/src/cli.rs
  - apps/stopslop/src/cli/render.rs
  - apps/stopslop/src/cli/search.rs
  - apps/stopslop/src/main.rs
  - apps/stopslop/ui/openapi.json
  - apps/stopslop/ui/package.json
  - apps/stopslop/ui/src/api/http.ts
  - apps/stopslop/ui/src/api/routes.ts
  - apps/stopslop/ui/src/layout.tsx
  - apps/stopslop/ui/src/main.tsx
  - apps/stopslop/vscode/package.json
  - apps/stopslop/vscode/src/cli.ts
  - apps/stopslop/vscode/src/extension.ts
  - domain/linting/crates/command/src/command.rs
  - domain/linting/crates/host/src/module.rs
  - domain/parsing/crates/packaging/src/pack.rs
  - domain/workflows/crates/toolbox/src/registry.rs
  - domain/workflows/crates/toolbox/src/reply.rs
  - domain/workflows/crates/workflow/src/lib.rs
  - domain/workflows/crates/workflow/src/start.rs
  directories:
  - apps/stopslop/ui/src/pages/design/schema
reviewed:
  action.yml: 226b23725f2064c5
  apps/mcp/Cargo.toml: 7754bbb1a68cbec3
  apps/mcp/src/main.rs: 4c76e8480d0ad281
  apps/mcp/src/reply.rs: e28780f6ac255e34
  apps/mcp/src/server.rs: addd45e8eba5450a
  apps/mcp/src/ui.rs: b3ef5081bec58d46
  apps/stopslop/Cargo.toml: 137e2865031ca406
  apps/stopslop/build.rs: 1bbb16bd55b3c8b0
  apps/stopslop/src/api/assets.rs: ef75080fb78c8cc0
  apps/stopslop/src/api/routes.rs: 0991ee2a933f385b
  apps/stopslop/src/api/routes/architecture.rs: 1c647c0c3f1a4fa5
  apps/stopslop/src/api/routes/map.rs: 6057e5d4d84ee4a6
  apps/stopslop/src/api/routes/run/instructions.rs: 367a5831603fd385
  apps/stopslop/src/api/routes/tools.rs: 07a7ecf65839087d
  apps/stopslop/src/api/server.rs: 99a91e83f401edab
  apps/stopslop/src/cli.rs: 1add20bc81abe1be
  apps/stopslop/src/cli/render.rs: e3573c5a53995c97
  apps/stopslop/src/cli/search.rs: db8d7f7a2ccdb017
  apps/stopslop/src/main.rs: 8f0fde261bdb5e5f
  apps/stopslop/ui/openapi.json: 2a8167786cbaca40
  apps/stopslop/ui/package.json: b2fdb0969e30612c
  apps/stopslop/ui/src/api/http.ts: b7b6b9665fc9d491
  apps/stopslop/ui/src/api/routes.ts: a1b8447266079096
  apps/stopslop/ui/src/layout.tsx: 2c906455c7c02594
  apps/stopslop/ui/src/main.tsx: bcffbc20913230cf
  apps/stopslop/ui/src/pages/design/schema: 3599f620a9a1a447
  apps/stopslop/vscode/package.json: bb5c9b1acd5d1433
  apps/stopslop/vscode/src/cli.ts: 8ffd6bea3d92d446
  apps/stopslop/vscode/src/extension.ts: 03bd052d4ead1795
  domain/linting/crates/command/src/command.rs: bd1ba96ef7e4cbd1
  domain/linting/crates/host/src/module.rs: 827d2c3e9d4f7f5d
  domain/parsing/crates/packaging/src/pack.rs: 8ae8f4a72f10061b
  domain/workflows/crates/toolbox/src/registry.rs: 4b417ecca9c63a68
  domain/workflows/crates/toolbox/src/reply.rs: 9bead073a7f3bfe1
  domain/workflows/crates/workflow/src/lib.rs: 0130ab8ac64d089e
  domain/workflows/crates/workflow/src/start.rs: 430235dc57e7521c
---
# Which callers would a change affect?

## Steps

Identify the program first, then its public surface and the operation behind the selected entry. A browser page, a terminal command and an agent tool can reach the same operation.

### Packages

| Package | Responsibility |
| --- | --- |
| `mcp` | Serve project tools to agents over the Model Context Protocol. |
| `stopslop (Cargo)` | Serve terminal commands, a local HTTP API and the management UI. |
| `stopslop-ui` | Show project evidence and edit definitions in a browser. |
| `stopslop (VS Code)` | Attach review feedback and show findings in the editor. |

### Behavior

A program decides behavior specific to its host. The extension schedules checks. The domain still defines what counts as a violation. Workflow execution controls which tools an assignment can use.

| Decision owner | Operation | Implementation | Result and limits |
| --- | --- | --- | --- |
| Stopslop executable | Serve the web UI | `stopslop (Cargo)` | Make the web application and project API available on a local address. |
| MCP server | Open the project UI | `mcp` | Start the local UI or return the existing URL. Only the session that started a managed server closes it. |
| Stopslop executable | Describe the HTTP API | `stopslop (Cargo)` | Return the machine-readable contract for the local web server. |
| Stopslop executable | List project tools | `stopslop (Cargo)` | Return the tools and input schemas available to the web application. |
| Workflow execution | Dispatch a tool | `toolbox` | Resolve the requested tool and scope it to the correct project or assignment. |
| VS Code extension | Refresh editor feedback | `stopslop (VS Code)` | Refresh project notes and diagnostics in the editor. |
| Stopslop executable | Build the layer map | `stopslop (Cargo)` | Show project files and their dependency structure in the browser. |
| Stopslop executable | Inspect project setup | `stopslop (Cargo)` | Show policy text, lock status and the setup step for an unconfigured project. |
| VS Code extension | Open an editor note | `stopslop (VS Code)` | Navigate to the reviewed source in the editor. |
| VS Code extension | Copy project feedback | `stopslop (VS Code)` | Copy review notes for the selected project to the clipboard. |
| Stopslop executable | Prepare project search | `stopslop (Cargo)` | Initialize indexed code, refresh knowledge vectors and report the count of new knowledge vectors. |
| VS Code extension | Schedule an editor check | `stopslop (VS Code)` | Recheck the current project after a burst of saves. |

### Running programs

| Program | Built from | Entry | Responsibility |
| --- | --- | --- | --- |
| Stopslop executable | `stopslop (Cargo)` | `stopslop` | Run local commands or serve one project to the browser. |
| MCP server | `mcp` | `mcp` | Give a connected agent access to the project selected for this session. |
| Browser application | `stopslop-ui` | `index.html` | Browse the project, edit its definitions and review proposed changes. |
| VS Code extension | `stopslop (VS Code)` | `activate` | Collect feedback and check the current editor project. |
| GitHub Action | Composite action | `action.yml` | Check a project during a GitHub Actions job. |

### Published interfaces

| Provider | Interface | Channel | Caller | Availability |
| --- | --- | --- | --- | --- |
| Stopslop executable | Command line | CLI | Developers, editors and CI jobs | Default |
| Stopslop executable | Local HTTP API | HTTP | Local clients | The executable is serving the project in UI mode. |
| MCP server | Agent tools | MCP over stdio | External agents | The selected project and assignment control access. |
| VS Code extension | Editor commands | VS Code | Reviewers working in an editor | Default |
| Browser application | Web pages | Browser navigation | People reviewing a project | The UI bundle must be built before compiling the server. |
| workflow | Workflow library | Rust | Rust callers that manage runs | Default |

### Confirmed clients

| Caller | Interface | Use |
| --- | --- | --- |
| VS Code extension | Command line | Initialize the project, read and change annotations, and check with `--no-run`. |
| GitHub Action | Command line | Run `stopslop check` in CI. |
| MCP server | Command line | Launch the adjacent executable in UI mode on request. |
| Browser application | Local HTTP API | Read the map and diagnostics, edit project knowledge, preview workflows and review runs. The client omits `POST /api/runs`. |
| Read a manifest | Reader interface | Decode a manifest with inherited metadata. |
| Read a workspace | Reader interface | Read package membership and inherited settings. |
| Resolve import aliases | Reader interface | Resolve aliases from a language-specific settings file. |
| Check a version | Reader interface | Ask whether a version satisfies a package constraint. |
| Read rule documentation | Rule interface | Read the documentation embedded by the rule author. |
| Evaluate a rule | Rule interface | Run the selected rule over the configured repository facts. |
| Evaluate a rule | Rule interface | Collect reference positions so the host can filter incoming violations. |

### Tool replies

MCP returns a single text block for each result or error. `workflow_claim` and `workflow_brief` share one Markdown renderer with **Agent instructions** in **Runs**. Draft previews use the same formatter for output names, checks and required fields. An unusually long brief includes a byte offset for the next page. Examples, individual skills and earlier results are available on request.

`workflow_output` preserves Markdown and formats structured data before splitting long answers into pages. Continue with the offset returned by the same tool. Patch pages preserve the original diff.

The HTTP tool explorer uses the structured result directly. Use `--json` to read a complete CLI result. For example, `search clusters` prints one excerpt per group by default. Keep structured callers independent of the wording in the MCP reply.

### Browser availability

The Stopslop executable bundles the Browser application from `ui/dist` at compile time. Building Cargo targets alone can leave a working API with no start page. Build the UI first.

See the [entry points for each operation](#/docs/documents/code/entry-points) and [direct dependencies for each package](#/docs/documents/code/dependencies).

### Read the Code graph

Open [Code](#/graph?graph=Code) to see all entities and their connections. Point to **Start a run** or focus it with Tab to highlight its callers and effects. Select it for sources and notes. Select a connection to read its evidence. A flow explains the order of steps.

Choose **Packages** for dependencies. Cards show one sample operation when available. Select a card for its operations and connections. Its highlight stays as the pointer moves. **Fit to view** keeps **Packages** selected. **Full graph** restores every entity and relationship.

For an agent, `knowledge_read(graph="Code", focus="Start a run")` reaches the same evidence. Add `summary=true` for immediate connections. To check a specific caller, search for the exact route or command and compare it with the entries the caller uses. An unlisted caller means we have no evidence of that use.

## Checks

In MCP, pass `details=true` to `code_expand`, `arch_overview` or `workflow_status` for the longer reply. Verify the same target, path or run is selected. The HTTP tool contract keeps its structured result. For `code_expand`, inspect the resolved callers separately from possible name matches.

Removing a button only changes access through the browser. Check API, CLI and agent access before retiring an operation. By default MCP serves one project. With `--anywhere` the caller selects it. With `--assignment` the server omits `ui_start` and rejects direct calls. Consult [workflow execution](#/docs/documents/code/workflows) before retrying a failed start.

The browser gets each skill’s selected tags from `GET /api/catalog` and the allowed domains from the generated API client. **By intent** calls the catalog search tool. Try the same domain and question from MCP. Check that both callers show only matching skills and that an older project skill without tags still opens.

Open a graph and choose a stored container label to edit it. A group inferred from a relationship has a label and count but no edit button. The same distinction holds in the card view.

If another submission wins while a check runs, the assignment can advance before the result is saved. Read its status again. Evidence for the old position cannot satisfy the new task.
