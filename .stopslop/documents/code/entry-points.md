---
template: process
directory: '.'
dependencies:
  files:
  - action.yml
  - apps/mcp/src/reply.rs
  - apps/mcp/src/reply/workflow.rs
  - apps/mcp/src/server.rs
  - apps/mcp/src/ui.rs
  - apps/stopslop/src/api/design.rs
  - apps/stopslop/src/api/routes/annotations.rs
  - apps/stopslop/src/api/routes/architecture.rs
  - apps/stopslop/src/api/routes/catalog.rs
  - apps/stopslop/src/api/routes/descriptions.rs
  - apps/stopslop/src/api/routes/docs.rs
  - apps/stopslop/src/api/routes/flows.rs
  - apps/stopslop/src/api/routes/knowledge.rs
  - apps/stopslop/src/api/routes/knowledge/notes.rs
  - apps/stopslop/src/api/routes/knowledge/ontologies.rs
  - apps/stopslop/src/api/routes/logs.rs
  - apps/stopslop/src/api/routes/map.rs
  - apps/stopslop/src/api/routes/openapi.rs
  - apps/stopslop/src/api/routes/previews.rs
  - apps/stopslop/src/api/routes/problems.rs
  - apps/stopslop/src/api/routes/run.rs
  - apps/stopslop/src/api/routes/run/approvals.rs
  - apps/stopslop/src/api/routes/run/assignments.rs
  - apps/stopslop/src/api/routes/run/claims.rs
  - apps/stopslop/src/api/routes/run/consolidations.rs
  - apps/stopslop/src/api/routes/run/diffs.rs
  - apps/stopslop/src/api/routes/run/history.rs
  - apps/stopslop/src/api/routes/run/instructions.rs
  - apps/stopslop/src/api/routes/run/outputs.rs
  - apps/stopslop/src/api/routes/run/submissions.rs
  - apps/stopslop/src/api/routes/selections.rs
  - apps/stopslop/src/api/routes/targets.rs
  - apps/stopslop/src/api/routes/templates.rs
  - apps/stopslop/src/api/routes/tools.rs
  - apps/stopslop/src/cli.rs
  - apps/stopslop/src/cli/docs.rs
  - apps/stopslop/src/cli/project.rs
  - apps/stopslop/src/cli/render.rs
  - apps/stopslop/src/cli/search.rs
  - apps/stopslop/src/cli/workflow.rs
  - apps/stopslop/src/cli/workflow/owner.rs
  - apps/stopslop/src/cli/workflow/view.rs
  - apps/stopslop/ui/openapi.json
  - apps/stopslop/ui/src/_components/studio/runs.tsx
  - apps/stopslop/ui/src/_components/studio/runs/instructions.tsx
  - apps/stopslop/ui/src/_components/studio/runs/output.tsx
  - apps/stopslop/ui/src/_components/studio/runs/review.tsx
  - apps/stopslop/ui/src/api/http.ts
  - apps/stopslop/ui/src/api/routes.ts
  - apps/stopslop/ui/src/layout.tsx
  - apps/stopslop/ui/src/pages/tools/page.tsx
  - apps/stopslop/ui/src/root.tsx
  - apps/stopslop/vscode/package.json
  - apps/stopslop/vscode/src/cli.ts
  - apps/stopslop/vscode/src/extension.ts
  - domain/indexing/crates/index/src/navigation.rs
  - domain/indexing/crates/index/src/search.rs
  - domain/linting/crates/arch/src/checks.rs
  - domain/linting/crates/command/src/command.rs
  - domain/linting/crates/host/src/trust.rs
  - domain/linting/rule.wit
  - domain/parsing/package.wit
  - domain/workflows/crates/toolbox/src/annotations.rs
  - domain/workflows/crates/toolbox/src/architecture.rs
  - domain/workflows/crates/toolbox/src/catalog.rs
  - domain/workflows/crates/toolbox/src/delegation.rs
  - domain/workflows/crates/toolbox/src/design.rs
  - domain/workflows/crates/toolbox/src/docs.rs
  - domain/workflows/crates/toolbox/src/registry.rs
  - domain/workflows/crates/toolbox/src/reply.rs
  - domain/workflows/crates/toolbox/src/search.rs
  - domain/workflows/crates/toolbox/src/tool.rs
  - domain/workflows/crates/workflow/src/claim.rs
  - domain/workflows/crates/workflow/src/database.rs
  - domain/workflows/crates/workflow/src/lib.rs
  - domain/workflows/crates/workflow/src/question.rs
  - domain/workflows/crates/workflow/src/start.rs
  - domain/workflows/crates/workflow/src/submission.rs
reviewed:
  action.yml: 226b23725f2064c5
  apps/mcp/src/reply.rs: e28780f6ac255e34
  apps/mcp/src/reply/workflow.rs: 3f11026e33b9858e
  apps/mcp/src/server.rs: addd45e8eba5450a
  apps/mcp/src/ui.rs: b3ef5081bec58d46
  apps/stopslop/src/api/design.rs: 3de267c568b1f29b
  apps/stopslop/src/api/routes/annotations.rs: 91466f6d302221b1
  apps/stopslop/src/api/routes/architecture.rs: 1c647c0c3f1a4fa5
  apps/stopslop/src/api/routes/catalog.rs: cc330ac7d7159086
  apps/stopslop/src/api/routes/descriptions.rs: aae013203fbe01bc
  apps/stopslop/src/api/routes/docs.rs: f52d31cb6c74e22b
  apps/stopslop/src/api/routes/flows.rs: f013f293311b608b
  apps/stopslop/src/api/routes/knowledge.rs: 8e1ed093c88297ce
  apps/stopslop/src/api/routes/knowledge/notes.rs: d2a22475d0ea4f89
  apps/stopslop/src/api/routes/knowledge/ontologies.rs: 5a240cdfd87eb51d
  apps/stopslop/src/api/routes/logs.rs: 2a234c8b11b0a900
  apps/stopslop/src/api/routes/map.rs: 6057e5d4d84ee4a6
  apps/stopslop/src/api/routes/openapi.rs: 3b01d6460b25b5a3
  apps/stopslop/src/api/routes/previews.rs: 546e8821dd98619a
  apps/stopslop/src/api/routes/problems.rs: 28a28290e5ebe6c0
  apps/stopslop/src/api/routes/run.rs: f542f668cdc39129
  apps/stopslop/src/api/routes/run/approvals.rs: 40708a74e8c07599
  apps/stopslop/src/api/routes/run/assignments.rs: ce3ebae1e2b5e3b6
  apps/stopslop/src/api/routes/run/claims.rs: fc8f2fbee013dd36
  apps/stopslop/src/api/routes/run/consolidations.rs: 4eb1d6e5f0ee22d1
  apps/stopslop/src/api/routes/run/diffs.rs: 0991f67f972cf858
  apps/stopslop/src/api/routes/run/history.rs: 6dc6c99e4436a8ec
  apps/stopslop/src/api/routes/run/instructions.rs: 367a5831603fd385
  apps/stopslop/src/api/routes/run/outputs.rs: 5643a5640bf913b3
  apps/stopslop/src/api/routes/run/submissions.rs: 763c847ade328928
  apps/stopslop/src/api/routes/selections.rs: beda3467fec8d140
  apps/stopslop/src/api/routes/targets.rs: e9e3e3e79648c13a
  apps/stopslop/src/api/routes/templates.rs: 7e8fccde8eb14731
  apps/stopslop/src/api/routes/tools.rs: 07a7ecf65839087d
  apps/stopslop/src/cli.rs: 1add20bc81abe1be
  apps/stopslop/src/cli/docs.rs: b28c8cd996cda1cc
  apps/stopslop/src/cli/project.rs: 5b3b413bad666e90
  apps/stopslop/src/cli/render.rs: e3573c5a53995c97
  apps/stopslop/src/cli/search.rs: db8d7f7a2ccdb017
  apps/stopslop/src/cli/workflow.rs: 4b3c094447ef14a4
  apps/stopslop/src/cli/workflow/owner.rs: fb346069a6dcb384
  apps/stopslop/src/cli/workflow/view.rs: f099dcdbdfb3ec22
  apps/stopslop/ui/openapi.json: 2a8167786cbaca40
  apps/stopslop/ui/src/_components/studio/runs.tsx: 1d0152c2ee0df3b3
  apps/stopslop/ui/src/_components/studio/runs/instructions.tsx: 6ed3c8618778b75e
  apps/stopslop/ui/src/_components/studio/runs/output.tsx: 8c6a6b85bbbc1b88
  apps/stopslop/ui/src/_components/studio/runs/review.tsx: 333d4134d6e9f108
  apps/stopslop/ui/src/api/http.ts: b7b6b9665fc9d491
  apps/stopslop/ui/src/api/routes.ts: a1b8447266079096
  apps/stopslop/ui/src/layout.tsx: 2c906455c7c02594
  apps/stopslop/ui/src/pages/tools/page.tsx: f4dcf4d63a93cd8d
  apps/stopslop/ui/src/root.tsx: 0cdae3ffad4911b3
  apps/stopslop/vscode/package.json: bb5c9b1acd5d1433
  apps/stopslop/vscode/src/cli.ts: 8ffd6bea3d92d446
  apps/stopslop/vscode/src/extension.ts: 03bd052d4ead1795
  domain/indexing/crates/index/src/navigation.rs: ca6588917d2e3485
  domain/indexing/crates/index/src/search.rs: eaa09c81852d7215
  domain/linting/crates/arch/src/checks.rs: 2d05b5a7bf0881c8
  domain/linting/crates/command/src/command.rs: bd1ba96ef7e4cbd1
  domain/linting/crates/host/src/trust.rs: f86383c2131d5925
  domain/linting/rule.wit: 269218b3923e6f7c
  domain/parsing/package.wit: c25c4c54c31d083d
  domain/workflows/crates/toolbox/src/annotations.rs: fbc1625f9344b7e7
  domain/workflows/crates/toolbox/src/architecture.rs: a3ae60203a4cff7b
  domain/workflows/crates/toolbox/src/catalog.rs: 02cff8884f7a70c8
  domain/workflows/crates/toolbox/src/delegation.rs: cfd93718961836d2
  domain/workflows/crates/toolbox/src/design.rs: 05c44a6abbdfc0c6
  domain/workflows/crates/toolbox/src/docs.rs: 37fc41ff33a3cdb7
  domain/workflows/crates/toolbox/src/registry.rs: 4b417ecca9c63a68
  domain/workflows/crates/toolbox/src/reply.rs: 9bead073a7f3bfe1
  domain/workflows/crates/toolbox/src/search.rs: c0b07412e0182d7a
  domain/workflows/crates/toolbox/src/tool.rs: 46e5abd11b542555
  domain/workflows/crates/workflow/src/claim.rs: 31c867395188c68c
  domain/workflows/crates/workflow/src/database.rs: b75686e2db3c2449
  domain/workflows/crates/workflow/src/lib.rs: 0130ab8ac64d089e
  domain/workflows/crates/workflow/src/question.rs: a94b0b1e1a00cad5
  domain/workflows/crates/workflow/src/start.rs: 430235dc57e7521c
  domain/workflows/crates/workflow/src/submission.rs: 205e2aa49bb96387
---
# Who can do what in Stopslop?

## Steps

A developer can start a workflow from the command line. An agent can start the same workflow through MCP. The local HTTP server also has a start route. The browser lets the owner preview a plan, compare results and apply a reviewed change. It omits the start action. Browser checks skip rules that run external programs, so CI can report more findings.

Use the tables to find the operation behind a command, tool or route. Follow the [workflow rules](#/docs/documents/code/workflows) for the conditions that govern every caller.

### Command line

| Entry | Operation | Limits |
| --- | --- | --- |
| `overview` | Explain the architecture | — |
| `dependencies` | Inspect dependencies | — |
| `place` | Explain file placement | — |
| `check` | Check the project | The editor adds `--no-run` to skip external tools. An explicit check reruns the rules even with a recent UI report. |
| `gaps` | Find gaps in coverage | — |
| `catalog` | List available checks | — |
| `describe` | Explain a policy term | — |
| `add` | Add catalog entries | — |
| `lock` | Pin the specification | — |
| `fmt` | Format the specification | — |
| `upgrade` | Update catalog URLs | — |
| `init` | Initialize a project | — |
| `openapi` | Describe the HTTP API | — |
| `ui` | Serve the web UI | — |
| `docs read` | Read documents | — |
| `docs append` | Append to a document | — |
| `docs save` | Save a document | — |
| `docs templates` | Read templates | — |
| `docs templates-create` | Maintain templates | — |
| `docs templates-edit` | Maintain templates | — |
| `docs templates-delete` | Maintain templates | — |
| `annotations read` | Read annotations | Lists the source range, note and revision. Use the returned offset for the next page. |
| `annotations save` | Save an annotation | — |
| `annotations delete` | Remove an annotation | — |
| `workflow list` | Read guidance | — |
| `workflow runs` | List runs | Check for a new run before retrying a timed-out start. |
| `workflow status` | Read run status | — |
| `workflow preview` | Preview instructions | — |
| `workflow brief` | Inspect an assignment | — |
| `workflow diff` | Inspect a diff | — |
| `workflow output` | Read an output | Use the numeric output ID from the run. A text result is the agent’s Markdown. |
| `workflow start` | Start a run | Check workflow runs after a timeout. |
| `workflow claim` | Claim an assignment | — |
| `workflow submit` | Submit task evidence | — |
| `workflow consolidate` | Consolidate a stage | — |
| `workflow approve` | Record approval | The owner confirms in a terminal. |
| `workflow apply` | Apply reviewed changes | The owner confirms in a terminal. |
| `workflow cancel` | Cancel a run | — |
| `workflow forget` | Forget a run | Releases stored changes for a closed run. Applied edits and activity logs survive. |
| `search init` | Prepare project search | — |
| `search clusters` | Group search results | — |
| `search watch` | Watch the project | — |
| `search status` | Inspect the index | — |
| `search explore` | Query the local index | — |
| `search about` | Query the local index | — |
| `search find` | Query the local index | — |
| `search like` | Query the local index | — |
| `search show` | Query the local index | Try a declaration first. Only a miss permits an indexed path or `path:line`. |
| `search outline` | Query the local index | — |
| `search files` | Query the local index | — |
| `search callers` | Query the local index | — |
| `search callees` | Query the local index | — |
| `search impact` | Query the local index | — |
| `search affected` | Query the local index | — |
| `search unused` | Query the local index | — |

### Agent tools

| Entry | Operation | Limits |
| --- | --- | --- |
| `code_search` | Find code | — |
| `code_outline` | Find code | — |
| `code_expand` | Find code | Only resolved dependencies expand with depth. |
| `code_impact` | Trace a change | — |
| `arch_overview` | Explain the architecture | Without a path. |
| `arch_dependencies` | Inspect dependencies | — |
| `arch_rules` | Explain a policy term | With names supplied. |
| `arch_check` | Check the project | Skips rules that execute programs. |
| `docs_read` | Read documents | — |
| `docs_append` | Append to a document | — |
| `docs_save` | Save a document | — |
| `docs_templates_read` | Read templates | — |
| `docs_templates_create` | Maintain templates | — |
| `docs_templates_edit` | Maintain templates | — |
| `docs_templates_delete` | Maintain templates | — |
| `docs_search` | Search documents | — |
| `annotations_read` | Read annotations | — |
| `annotations_save` | Save an annotation | — |
| `annotations_delete` | Remove an annotation | — |
| `annotations_search` | Search annotations | — |
| `knowledge_graphs` | List design graphs | List graphs. Use knowledge_read for the contents. |
| `ontology_read` | Inspect an ontology | — |
| `ontology_save` | Define an ontology | — |
| `knowledge_notes` | Read design feedback | — |
| `knowledge_manage` | Manage graphs | — |
| `knowledge_note` | Discuss a design | — |
| `knowledge_read` | Trace design evidence | — |
| `knowledge_senses` | Compare word senses | — |
| `knowledge_save` | Change a graph | — |
| `knowledge_link` | Link design to code | — |
| `knowledge_evaluate` | Evaluate a policy | — |
| `flows_read` | Inspect flows | — |
| `flows_save` | Define a flow | — |
| `flows_run` | Simulate a scenario | — |
| `workflow_start` | Start a run | Hidden in the browser’s Tools menu. |
| `workflow_status` | Read run status | See the current task, ready groups, blockers and next action for the main agent. |
| `workflow_brief` | Inspect an assignment | Read the current task, a named skill or the worked example. Continue long instructions at the returned offset. |
| `workflow_claim` | Claim an assignment | Return the delegate’s Markdown and any checkout path. The current task determines write access. |
| `workflow_submit` | Submit task evidence | Submit the current position. Give each text output one Markdown string. A single group advances after its final verified task. |
| `workflow_consolidate` | Consolidate a stage | The main agent records one decision for parallel groups. |
| `workflow_diff` | Inspect a diff | — |
| `workflow_inputs` | Read an output | Search allowed input names for this assignment, newest first. |
| `workflow_output` | Read an output | Read a result by numeric ID. MCP pages the rendered text. Use its next offset with the same tool. |
| `catalog_read` | Read guidance | — |
| `catalog_save` | Save guidance | — |
| `catalog_delete` | Remove a project definition | — |
| `catalog_search` | Find guidance | — |
| `ui_start` | Open the project UI | Project sessions only. Reuses the current server. |
| `arch_overview` | Explain file placement | With a path. |
| `arch_overview` | Find gaps in coverage | Without a path, include up to 25 gaps. |
| `arch_rules` | List available checks | Without names. |

### Local HTTP API

| Entry | Operation | Limits |
| --- | --- | --- |
| `POST /api/annotation-targets` | Preview an annotation target | — |
| `GET /api/annotations` | Read annotations | — |
| `POST /api/annotations` | Save an annotation | — |
| `GET /api/annotations/{id}` | Read annotations | — |
| `PUT /api/annotations/{id}` | Save an annotation | — |
| `DELETE /api/annotations/{id}` | Remove an annotation | — |
| `GET /api/architecture` | Inspect project setup | — |
| `GET /api/assignments/{assignment}/brief` | Inspect an assignment | Read assignment details for the owner. |
| `GET /api/assignments/{assignment}/instructions` | Inspect an assignment | Preview the delegate’s Markdown for the current task and position. |
| `POST /api/assignments/{assignment}/approvals` | Record approval | — |
| `POST /api/assignments/{assignment}/claims` | Claim an assignment | — |
| `POST /api/assignments/{assignment}/submissions` | Submit task evidence | — |
| `POST /api/assignments/{assignment}/consolidations` | Consolidate a stage | — |
| `GET /api/catalog` | Read guidance | Read effective definitions and the task IDs and review modes used by the editor. |
| `GET /api/catalog/{kind}/{id}` | Compare guidance | — |
| `PUT /api/catalog/{kind}/{id}` | Save guidance | — |
| `DELETE /api/catalog/{kind}/{id}` | Remove a project definition | — |
| `GET /api/descriptions/{name}` | Explain a policy term | — |
| `GET /api/docs` | Read documents | — |
| `GET /api/docs/{id}` | Read documents | — |
| `PUT /api/docs/{id}` | Save a document | — |
| `GET /api/flows` | Inspect flows | — |
| `POST /api/flows` | Define a flow | — |
| `POST /api/flows/{name}/runs` | Simulate a scenario | — |
| `GET /api/knowledge` | Load a design for display | — |
| `POST /api/knowledge` | Manage graphs | — |
| `PATCH /api/knowledge` | Change a graph | — |
| `POST /api/knowledge/notes` | Discuss a design | — |
| `POST /api/knowledge/ontologies` | Define an ontology | — |
| `GET /api/logs` | Inspect activity | — |
| `POST /api/outputs/{id}/pages` | Read an output | Follow the offset when the response has another page. |
| `GET /api/runs` | List runs | — |
| `POST /api/runs` | Start a run | The browser skips this route. |
| `GET /api/runs/{id}` | Read run status | — |
| `DELETE /api/runs/{id}` | Cancel a run | Cancel only. Keep the saved history. |
| `POST /api/runs/{id}/applications` | Apply reviewed changes | The owner selects the reviewed result. |
| `POST /api/runs/{id}/diffs` | Inspect a diff | — |
| `GET /api/runs/{id}/previews/{stage}` | Read frozen instructions | Return the recorded Markdown for each task when available, otherwise its frozen definition with output requirements. |
| `POST /api/selections` | Find code | For a lookup or source selection. |
| `GET /api/templates` | Read templates | — |
| `POST /api/templates` | Maintain templates | — |
| `GET /api/templates/{id}` | Read templates | — |
| `PUT /api/templates/{id}` | Maintain templates | — |
| `DELETE /api/templates/{id}` | Maintain templates | — |
| `GET /api/tools` | List project tools | — |
| `POST /api/tools/{name}` | Dispatch a tool | The HTTP explorer receives structured results. MCP renders each reply as text. |
| `POST /api/workflow-previews` | Preview instructions | Resolve the editor’s draft and show the fields each agent must return. |
| `GET /map.json` | Build the layer map | — |
| `GET /openapi.json` | Describe the HTTP API | — |
| `GET /problems.json` | Check the project | Skips checks that run programs. May reuse a recent report on request. |
| `POST /api/selections` | Trace a change | For an impact request. |
| `GET /api/knowledge` | Inspect an ontology | With the catalog flag. |

### Editor commands

| Entry | Operation | Limits |
| --- | --- | --- |
| `stopslop.annotate` | Save an annotation | — |
| `stopslop.annotateFunction` | Save an annotation | — |
| `stopslop.annotateFile` | Save an annotation | — |
| `stopslop.annotateFolder` | Save an annotation | — |
| `stopslop.openNote` | Open an editor note | — |
| `stopslop.edit` | Save an annotation | — |
| `stopslop.remove` | Remove an annotation | — |
| `stopslop.copyFeedback` | Copy project feedback | — |
| `stopslop.refresh` | Refresh editor feedback | — |
| `stopslop.check` | Check the project | Invokes check with --no-run. |
| `stopslop.showNotes` | Read annotations | — |

### Web pages

| Entry | Operation | Limits |
| --- | --- | --- |
| `/overview` | Check the project | Shows a report alongside recent activity. |
| `/layers` | Build the layer map | — |
| `/rules` | Inspect project setup | — |
| `/issues` | Check the project | — |
| `/logs` | Inspect activity | — |
| `/ontology` | Inspect an ontology | — |
| `/graph` | Load a design for display | — |
| `/flows` | Inspect flows | — |
| `/docs/documents` | Read documents | — |
| `/docs/annotations` | Read annotations | — |
| `/docs/templates` | Read templates | — |
| `/skills` | Read guidance | — |
| `/tasks` | Read guidance | — |
| `/workflows` | Read guidance | — |
| `/runs` | List runs | — |
| `/tools` | List project tools | — |
| `/overview` | Inspect activity | Lists recent activity. |
| `/workflows` | Preview instructions | When a reviewer opens the instructions for a stage. |
| `/runs` | Cancel a run | Cancel active work while keeping its history. |
| `/runs` | Record approval | The owner confirms a pending approval. |
| `/runs` | Read frozen instructions | Choose **Instructions** and select a stage. |
| `/runs` | Inspect an assignment | **Agent instructions** shows the current task. Open a previous task to read its saved Markdown when available. |
| `/runs` | Inspect a diff | Choose **Run diff** for the patch or **Files** for changed paths. A stage or group can have its own diff. |
| `/runs` | Apply reviewed changes | When the reviewer asks to apply the selected result. |
| `/tools` | Dispatch a tool | After choosing an available tool. The page excludes workflow_start. |

### Workflow library

| Entry | Operation | Limits |
| --- | --- | --- |
| `Start::execute` | Start a run | — |
| `Apply::execute` | Apply reviewed changes | — |
| `Claim::execute` | Claim an assignment | — |
| `Submit::execute` | Submit task evidence | — |
| `Approve::execute` | Record approval | — |
| `Project::status` | Read run status | — |
| `Project::brief` | Inspect an assignment | — |
| `Project::runs` | List runs | — |

### Reader interface

| Entry | Operation | Limits |
| --- | --- | --- |
| `manifest` | Decode a package manifest | — |
| `workspace` | Decode a workspace | — |
| `fits` | Compare package versions | — |
| `alias-file` | Decode alias settings | — |

### Rule interface

| Entry | Operation | Limits |
| --- | --- | --- |
| `about` | Describe a rule module | — |
| `check` | Check repository facts | — |
| `check-with-targets` | Attribute rule findings | — |

## Checks

Compare `workflow_status` with `workflow_status(details=true)` for a multiline request. Both must identify the same active stage. The expanded reply includes the remaining lines and the complete stage list.

Compare the CLI help, the MCP tool list, the OpenAPI contract and the VS Code manifest before removing an operation. Check access with each caller. A workflow writer can create or copy a graph. Save and restore named revisions outside workflow checkouts.

To find guidance, try `catalog_search` with `{"tag":"database"}` in an agent session with project access. Choose the domain from the tool schema. Compare the returned IDs with **Skills** filtered by the same tag. Supply a query as well to rank those skills. A brief-only delegate gets its assigned lessons directly.

Open **Runs** and choose a saved run. Check **Run details** for its ID. Its URL ends in `/workflows/runs/<id>`. A workflow definition with a numeric name still opens its own preview.

Use `stopslop workflow status <run>` to find the pending assignment. Open `stopslop workflow brief <assignment>` for its instructions. In either command, `--json` selects the structured result before text rendering.
