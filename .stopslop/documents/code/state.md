---
template: process
directory: '.'
dependencies:
  files:
  - .stopslop/stopslop.lock
  - .stopslop/stopslop.spec
  - Cargo.toml
  - apps/stopslop/src/api/routes/architecture.rs
  - apps/stopslop/src/api/routes/map.rs
  - apps/stopslop/src/cli/search.rs
  - apps/stopslop/vscode/src/cli.ts
  - apps/stopslop/vscode/src/extension.ts
  - domain/indexing/crates/graph/src/graph.rs
  - domain/indexing/crates/graph/src/linking.rs
  - domain/indexing/crates/index/src/embedding.rs
  - domain/indexing/crates/index/src/index.rs
  - domain/indexing/crates/index/src/navigation.rs
  - domain/indexing/crates/index/src/search.rs
  - domain/indexing/crates/index/src/search/status.rs
  - domain/indexing/crates/index/src/watcher.rs
  - domain/indexing/crates/store/src/annotations.rs
  - domain/indexing/crates/store/src/annotations/storage.rs
  - domain/indexing/crates/store/src/database/path.rs
  - domain/indexing/crates/store/src/docs.rs
  - domain/indexing/crates/store/src/docs/catalog.rs
  - domain/indexing/crates/store/src/docs/input.rs
  - domain/indexing/crates/store/src/logs/capture.rs
  - domain/indexing/crates/store/src/logs/entry.rs
  - domain/indexing/crates/store/src/logs/query.rs
  - domain/indexing/crates/store/src/logs/writer.rs
  - domain/knowledge/crates/knowledge/src/browse.rs
  - domain/knowledge/crates/knowledge/src/discussion.rs
  - domain/knowledge/crates/knowledge/src/edit.rs
  - domain/knowledge/crates/knowledge/src/files.rs
  - domain/knowledge/crates/knowledge/src/flows.rs
  - domain/knowledge/crates/knowledge/src/flows/read.rs
  - domain/knowledge/crates/knowledge/src/manage.rs
  - domain/knowledge/crates/knowledge/src/notes.rs
  - domain/knowledge/crates/knowledge/src/ontologies.rs
  - domain/knowledge/crates/knowledge/src/project.rs
  - domain/knowledge/crates/knowledge/src/references.rs
  - domain/knowledge/crates/knowledge/src/view.rs
  - domain/linting/crates/arch/src/arch.rs
  - domain/linting/crates/arch/src/linter.rs
  - domain/linting/crates/command/src/add.rs
  - domain/linting/crates/command/src/dependencies.rs
  - domain/linting/crates/command/src/format.rs
  - domain/linting/crates/command/src/gaps.rs
  - domain/linting/crates/command/src/overview.rs
  - domain/linting/crates/command/src/place.rs
  - domain/linting/crates/command/src/upgrade.rs
  - domain/linting/crates/host/src/module.rs
  - domain/parsing/crates/lang/src/parser.rs
  - domain/parsing/crates/source/src/code.rs
  - domain/parsing/crates/source/src/code/file.rs
  - domain/workflows/crates/toolbox/src/activity.rs
  - domain/workflows/crates/toolbox/src/registry.rs
  - domain/workflows/crates/toolbox/src/search.rs
  - domain/workflows/crates/workflow/src/catalog.rs
  - domain/workflows/crates/workflow/src/claim.rs
  - domain/workflows/crates/workflow/src/cleanup.rs
  - domain/workflows/crates/workflow/src/command.rs
  - domain/workflows/crates/workflow/src/consolidation.rs
  - domain/workflows/crates/workflow/src/database.rs
  - domain/workflows/crates/workflow/src/database/assignments.rs
  - domain/workflows/crates/workflow/src/database/history.rs
  - domain/workflows/crates/workflow/src/database/lifecycle.rs
  - domain/workflows/crates/workflow/src/database/outputs.rs
  - domain/workflows/crates/workflow/src/inputs.rs
  - domain/workflows/crates/workflow/src/integration.rs
  - domain/workflows/crates/workflow/src/library.rs
  - domain/workflows/crates/workflow/src/output.rs
  - domain/workflows/crates/workflow/src/paths.rs
  - domain/workflows/crates/workflow/src/run.rs
  - domain/workflows/crates/workflow/src/start.rs
  - domain/workflows/crates/workflow/src/submission.rs
  - domain/workflows/crates/workflow/src/verify.rs
  - domain/workflows/crates/workflow/src/verify/delivery.rs
  - packages/git/src/repository.rs
  - packages/git/src/snapshot.rs
  - packages/git/src/worktree.rs
  - schema.sql
reviewed:
  .stopslop/stopslop.lock: 87b2f2cc22433099
  .stopslop/stopslop.spec: 70995cf826a53ec7
  Cargo.toml: ebfd93d842bb0418
  apps/stopslop/src/api/routes/architecture.rs: 1c647c0c3f1a4fa5
  apps/stopslop/src/api/routes/map.rs: 6057e5d4d84ee4a6
  apps/stopslop/src/cli/search.rs: db8d7f7a2ccdb017
  apps/stopslop/vscode/src/cli.ts: 8ffd6bea3d92d446
  apps/stopslop/vscode/src/extension.ts: 03bd052d4ead1795
  domain/indexing/crates/graph/src/graph.rs: c1fabbcee1be2953
  domain/indexing/crates/graph/src/linking.rs: 06f49678b0de9939
  domain/indexing/crates/index/src/embedding.rs: 0690355dc88c8f3a
  domain/indexing/crates/index/src/index.rs: 327e2ae025332bf2
  domain/indexing/crates/index/src/navigation.rs: ca6588917d2e3485
  domain/indexing/crates/index/src/search.rs: eaa09c81852d7215
  domain/indexing/crates/index/src/search/status.rs: 02c5a759b2202533
  domain/indexing/crates/index/src/watcher.rs: 25e7961d4b438878
  domain/indexing/crates/store/src/annotations.rs: c1b64ca9531bb24b
  domain/indexing/crates/store/src/annotations/storage.rs: 24aa53efe880ebfb
  domain/indexing/crates/store/src/database/path.rs: 140cd5ea4c54b084
  domain/indexing/crates/store/src/docs.rs: 8ee146807e91f928
  domain/indexing/crates/store/src/docs/catalog.rs: 5c95ce8208d0fd84
  domain/indexing/crates/store/src/docs/input.rs: 1b94157cf10540ce
  domain/indexing/crates/store/src/logs/capture.rs: 90a58fc656eeab68
  domain/indexing/crates/store/src/logs/entry.rs: 25787b37efb0576c
  domain/indexing/crates/store/src/logs/query.rs: aaf3df82abb6dbe3
  domain/indexing/crates/store/src/logs/writer.rs: f002fccdf62ab92e
  domain/knowledge/crates/knowledge/src/browse.rs: 32d022025ad1be94
  domain/knowledge/crates/knowledge/src/discussion.rs: 9709f7c77090d34a
  domain/knowledge/crates/knowledge/src/edit.rs: 13cec94e7571816c
  domain/knowledge/crates/knowledge/src/files.rs: 9f35176722ec66e4
  domain/knowledge/crates/knowledge/src/flows.rs: b9a254aea2c72754
  domain/knowledge/crates/knowledge/src/flows/read.rs: fb33ead319c97778
  domain/knowledge/crates/knowledge/src/manage.rs: 1ba006a26fe88840
  domain/knowledge/crates/knowledge/src/notes.rs: 0b2cbae1183ddf35
  domain/knowledge/crates/knowledge/src/ontologies.rs: 6204ea0642a00944
  domain/knowledge/crates/knowledge/src/project.rs: 48e362545e2bb634
  domain/knowledge/crates/knowledge/src/references.rs: ad5552131aa81968
  domain/knowledge/crates/knowledge/src/view.rs: f11c59c205a42715
  domain/linting/crates/arch/src/arch.rs: 92fc627ae3402089
  domain/linting/crates/arch/src/linter.rs: a237f2c11fe0e01f
  domain/linting/crates/command/src/add.rs: e4186b9a780a4520
  domain/linting/crates/command/src/dependencies.rs: dbb9481dc2976ce4
  domain/linting/crates/command/src/format.rs: 46b2e16754458dde
  domain/linting/crates/command/src/gaps.rs: a934abae7818771b
  domain/linting/crates/command/src/overview.rs: f930a0259d290786
  domain/linting/crates/command/src/place.rs: 9bcadf6f3d988415
  domain/linting/crates/command/src/upgrade.rs: ef1c1c7b1ad46cc5
  domain/linting/crates/host/src/module.rs: 827d2c3e9d4f7f5d
  domain/parsing/crates/lang/src/parser.rs: 394b6ca83e5fd459
  domain/parsing/crates/source/src/code.rs: f590333fac588e54
  domain/parsing/crates/source/src/code/file.rs: ee8171dd59f62620
  domain/workflows/crates/toolbox/src/activity.rs: bd58104f54840c74
  domain/workflows/crates/toolbox/src/registry.rs: 4b417ecca9c63a68
  domain/workflows/crates/toolbox/src/search.rs: c0b07412e0182d7a
  domain/workflows/crates/workflow/src/catalog.rs: 84346f813ac7cfbb
  domain/workflows/crates/workflow/src/claim.rs: 31c867395188c68c
  domain/workflows/crates/workflow/src/cleanup.rs: e482c493e3225021
  domain/workflows/crates/workflow/src/command.rs: 544639e556bcf58b
  domain/workflows/crates/workflow/src/consolidation.rs: 6af130eccf5d74e8
  domain/workflows/crates/workflow/src/database.rs: b75686e2db3c2449
  domain/workflows/crates/workflow/src/database/assignments.rs: ad000387935b83ba
  domain/workflows/crates/workflow/src/database/history.rs: 5ec7a815d5e20f7e
  domain/workflows/crates/workflow/src/database/lifecycle.rs: 7fe48941d9f8adf6
  domain/workflows/crates/workflow/src/database/outputs.rs: 637fbab1703a6716
  domain/workflows/crates/workflow/src/inputs.rs: c23dc4b49616957c
  domain/workflows/crates/workflow/src/integration.rs: 2ed5e5c5a8cedadc
  domain/workflows/crates/workflow/src/library.rs: 4910fb273e26dbdc
  domain/workflows/crates/workflow/src/output.rs: c032ab4cdc3291bd
  domain/workflows/crates/workflow/src/paths.rs: a0e44861c623ee17
  domain/workflows/crates/workflow/src/run.rs: c520478a6d42882f
  domain/workflows/crates/workflow/src/start.rs: 430235dc57e7521c
  domain/workflows/crates/workflow/src/submission.rs: 205e2aa49bb96387
  domain/workflows/crates/workflow/src/verify.rs: 51b5279e63378bd8
  domain/workflows/crates/workflow/src/verify/delivery.rs: d3cb2ccdf0578223
  packages/git/src/repository.rs: 9e21f08cf9030611
  packages/git/src/snapshot.rs: 5758d07b302a8d5a
  packages/git/src/worktree.rs: fc10a0a0be13d6b9
  schema.sql: e399f0eac1267fdf
---
# What survives a change?

## Steps

Code, decisions and project guidance travel with Git. A local checkout also keeps a disposable database for search, run history and recent activity. Keep a proposed change in review until a person chooses to apply it. Applying updates the working tree and leaves staging to the developer.

For columns and foreign keys, open the [Database graph](#/graph?graph=Database). For the behavior behind each entry, see the [caller guide](#/docs/documents/code/entry-points).

| Resource | Purpose | Location | Lifetime |
| --- | --- | --- | --- |
| Project files | Source and configuration visible to local tools. | `Git working tree` | Includes unstaged edits until they are staged, committed or discarded. |
| Architecture policy | The project’s allowed dependencies, languages and checks. | `.stopslop/stopslop.spec` | Persists with the project when committed. |
| Module lock | The expected digests of the policy and pinned remote modules. | `.stopslop/stopslop.lock` | Persists with the project when committed. |
| Project documents | Goals, requirements, explanatory material and their review fingerprints. | `.stopslop/documents/` | Persists with the project when committed. |
| Review annotations | Feedback tied to files, folders or declarations. | `.stopslop/annotations/` | Persists with the project when committed. |
| Document templates | Project templates define sections and writing rules. A matching ID overrides the built-in template. | `.stopslop/templates/` | Persists with the project when committed. |
| Project definitions | Project additions and full overrides of the built-in catalog. | `.stopslop/{skills,tasks,workflows}/` | Persists with the project when committed. |
| Ontology definitions | Project vocabularies and the constraints that graphs must obey. | `.stopslop/ontologies/` | Persists with the project when committed. |
| Graph documents | Typed facts with evidence, notes, code links and saved graph revisions. | `.stopslop/kg/` | Persists with the project when committed. |
| Flow definitions | Separate procedures that refer to nodes in named graphs. | `.stopslop/flows/` | Persists with the project when committed. |
| Code index | Files, declarations, references, mentions, input fingerprints and text search. | `.stopslop/local/stopslop.db · code_*` | Rebuild from project inputs. |
| Search embeddings | Cached vectors and the original indexed input with a digest. | `.stopslop/local/stopslop.db · embedding` | Rebuild from the indexed content with the pinned model. |
| Embedding model | The pinned encoder used for semantic search. | `Local download cache` | Reuse the verified model until the cache or pin changes. |
| Run history | Frozen plans, stages, assignments, attempts and pointers to outputs. | `.stopslop/local/stopslop.db · workflow_*` | Local until forgotten or reset. |
| Activity records | Recent structured events, optionally associated with a run. | `.stopslop/local/stopslop.db · log` | Local and disposable. A run can be forgotten independently. |
| Run snapshots | Git objects held for review, merging and application. | `refs/stopslop/runs/` | Private references retain the objects until cleanup. |
| Assignment checkout | Temporary isolated files for an assignment requiring a checkout. | `.stopslop/local/worktrees/` | Remove after verifying the snapshot and when safe to release. |
| Output objects | Content-addressed JSON for submissions. Patch outputs refer to Git ranges instead. | `.stopslop/local/outputs/` | Kept while referenced by retained run outputs. |

### Run creation and review

| Operation | Relationship | Target | When or why |
| --- | --- | --- | --- |
| Start a run | uses | Freeze the plan | Resolve the workflow and its definitions. |
| Freeze the plan | uses | Read guidance | Look up the selected workflow in the effective catalog. |
| Start a run | uses | Capture the baseline | Keep a private baseline for the new run. |
| Start a run | uses | Record the run | Write the first stage against that baseline. |
| Start a run | uses | Release the baseline | Only if setup fails before the run is saved. |
| Start a run | uses | Read run status | Load the saved run for the response. |
| Capture the baseline | reads | Project files | Include the working files as they are when the run starts. |
| Capture the baseline | creates | Run snapshots | Hold the starting point without moving HEAD. |
| Record the run | creates | Run history | Commit the run and its first stage together. |
| List runs | reads | Run history | — |
| Read run status | reads | Run history | — |
| Inspect an assignment | reads | Run history | A preview leaves the assignment and checkout unchanged. Recorded instructions remain available after the checkout is released. |
| Inspect a diff | reads | Run history | — |
| Read an output | reads | Run history | Enforce publication, selection and blind access for both result names and contents. |
| Apply reviewed changes | reads | Run history | — |
| Read frozen instructions | reads | Run history | — |
| Forget a run | reads | Run history | — |
| Claim an assignment | uses | Isolate changes | When the assignment requires a new checkout. |
| Isolate changes | reads | Run snapshots | — |
| Isolate changes | creates | Assignment checkout | — |
| Release a checkout | releases | Assignment checkout | Only after checking that no unexpected edits would be lost. |
| Claim an assignment | writes | Run history | Keep the claimed task’s Markdown. After each merge, record how many groups finished so a retry continues from the first unfinished group. |
| Submit task evidence | writes | Run history | Save the verdict, outputs and transition together. A single group advances on its last verified task. Later checks use the latest accepted output from a selected group. |
| Record approval | writes | Run history | — |
| Consolidate a stage | writes | Run history | — |
| Cancel a run | writes | Run history | — |
| Submit task evidence | uses | Run required checks | When the task queues checks on a candidate snapshot. |
| Submit task evidence | uses | Retain structured output | For a Markdown answer or a structured value. |
| Submit task evidence | uses | Describe a patch | For an output that records file changes. |
| Submit task evidence | uses | Release a checkout | After the final task in a checked out assignment. |
| Consolidate a stage | uses | Run required checks | Verify the integrated result against the required checks. |
| Consolidate a stage | uses | Retain structured output | Keep the main agent’s decision and handoff for parallel groups. |
| Consolidate a stage | uses | Describe a patch | If integration produces a change. |
| Retain structured output | writes | Output objects | Reuse identical object contents by digest. |
| Describe a patch | reads | Run snapshots | — |
| Inspect a diff | reads | Run snapshots | — |
| Apply reviewed changes | reads | Run snapshots | — |
| Read an output | reads | Output objects | Read a page of Markdown, structured data or a diff. |
| Read an output | reads | Run snapshots | Generate patch output from the recorded range. |
| Apply reviewed changes | writes | Project files | Only for an accepted snapshot. Leave the result unstaged. |
| Apply reviewed changes | writes | Run history | Mark the run applied after the file update. |
| Cancel a run | uses | Release a checkout | When an active assignment owns a verified checkout. |
| Forget a run | uses | Release the baseline | For a closed run after all checkouts are gone. |
| Release the baseline | releases | Run snapshots | Remove the references for this run. Git controls physical object collection. |
| Forget a run | releases | Run history | Delete the run and its child rows. |
| Forget a run | releases | Output objects | Collect unreferenced JSON objects. |

### Policy, project knowledge and source review

| Operation | Relationship | Target | When or why |
| --- | --- | --- | --- |
| Check the project | reads | Architecture policy | — |
| Inspect project setup | reads | Architecture policy | — |
| Explain the architecture | reads | Architecture policy | — |
| Explain file placement | reads | Architecture policy | — |
| Inspect dependencies | reads | Architecture policy | — |
| Find gaps in coverage | reads | Architecture policy | The spec and lock count toward directory totals but never appear as unplaced files. |
| Build the layer map | reads | Architecture policy | — |
| Pin the specification | reads | Architecture policy | — |
| Format the specification | writes | Architecture policy | — |
| Update catalog URLs | writes | Architecture policy | — |
| Add catalog entries | writes | Architecture policy | — |
| Check the project | reads | Module lock | Require the exact specification and all remote module digests before using a cached result. |
| Inspect project setup | reads | Module lock | — |
| Pin the specification | writes | Module lock | — |
| Format the specification | writes | Module lock | — |
| Read project files | reads | Project files | — |
| Refresh the index | reads | Project files | — |
| Check the project | reads | Project files | — |
| Preview an annotation target | reads | Project files | — |
| Link design to code | reads | Project files | — |
| Read documents | reads | Project documents | — |
| Trace design evidence | reads | Project documents | — |
| Change a graph | reads | Project documents | — |
| Save a document | writes | Project documents | — |
| Append to a document | writes | Project documents | — |
| Read annotations | reads | Review annotations | — |
| Save an annotation | writes | Review annotations | — |
| Remove an annotation | releases | Review annotations | Remove the selected note at its expected revision. |
| Read templates | reads | Document templates | — |
| Save a document | reads | Document templates | — |
| Freeze the plan | reads | Document templates | — |
| Maintain templates | writes | Document templates | — |
| Read guidance | reads | Project definitions | — |
| Find guidance | reads | Project definitions | — |
| Compare guidance | reads | Project definitions | — |
| Save guidance | writes | Project definitions | — |
| Remove a project definition | releases | Project definitions | Remove only a project definition. A built-in with the same name becomes visible again. |
| Inspect an ontology | reads | Ontology definitions | — |
| Change a graph | reads | Ontology definitions | — |
| Load a design for display | reads | Ontology definitions | — |
| Define an ontology | writes | Ontology definitions | Validate affected graphs before replacing a project vocabulary. |
| List design graphs | reads | Graph documents | — |
| Load a design for display | reads | Graph documents | — |
| Trace design evidence | reads | Graph documents | — |
| Link design to code | reads | Graph documents | — |
| Read design feedback | reads | Graph documents | — |
| Define an ontology | reads | Graph documents | — |
| Define a flow | reads | Graph documents | — |
| Simulate a scenario | reads | Graph documents | — |
| Manage graphs | writes | Graph documents | — |
| Change a graph | writes | Graph documents | — |
| Discuss a design | writes | Graph documents | When feedback concerns a graph item. |
| Inspect flows | reads | Flow definitions | — |
| Read design feedback | reads | Flow definitions | — |
| Simulate a scenario | reads | Flow definitions | — |
| Change a graph | reads | Flow definitions | — |
| Define a flow | writes | Flow definitions | — |
| Discuss a design | writes | Flow definitions | When feedback concerns a flow step. |

### Code search and checks

| Operation | Relationship | Target | When or why |
| --- | --- | --- | --- |
| Prepare project search | uses | Initialize code search | Prepare code search for this repository. |
| Prepare project search | uses | Index project knowledge | Also refresh project knowledge vectors. |
| Initialize code search | uses | Fetch the embedding model | Resolve the pinned model in the local cache. |
| Initialize code search | uses | Refresh the index | Prepare current project facts for navigation. |
| Read project files | uses | Parse a file | For a source file with a recognized language. |
| Check the project | uses | Read project files | Read the source selected by the project policy. |
| Check the project | uses | Resolve references | For checks that inspect the repository graph. |
| Check the project | uses | Evaluate a rule | Only for configured rules permitted by the caller. |
| Watch the project | uses | Refresh the index | Batch edits before refreshing. An interrupted refresh retries without waiting for another edit. |
| Inspect a diff | uses | Read run status | Resolve the requested group or stage to a snapshot range. |
| Inspect the index | reads | Code index | — |
| Query the local index | reads | Code index | Resolve a file and its declarations in one snapshot. Read source bytes for the displayed revision. |
| Find code | reads | Code index | — |
| Trace a change | reads | Code index | — |
| Group search results | reads | Code index | — |
| Refresh the index | writes | Code index | Publish changed facts together. |
| Refresh the index | writes | Search embeddings | When the embedding model is available. |
| Fetch the embedding model | writes | Embedding model | When the pinned model is absent from the cache. |
| Index project knowledge | reads | Project documents | — |
| Search documents | reads | Project documents | — |
| Index project knowledge | reads | Review annotations | — |
| Search annotations | reads | Review annotations | — |
| Index project knowledge | reads | Project definitions | — |
| Index project knowledge | writes | Search embeddings | When a local encoder is available. |
| Initialize code search | reads | Embedding model | — |
| Group search results | reads | Search embeddings | Refresh the index with the installed model before grouping. Show representatives in the terminal and all members in JSON. |
| Search documents | reads | Search embeddings | When semantic matches are available alongside text ranking. |
| Search annotations | reads | Search embeddings | When semantic matches are available alongside text ranking. |
| Find guidance | reads | Search embeddings | When semantic matches are available alongside text ranking. |

### External events and their effects

| Operation | Relationship | Target | When or why |
| --- | --- | --- | --- |
| Dispatch a tool | uses | Report a tool result | For a tool call with a resolved project. |
| Report a tool result | emits | Tool call finished | Report the outcome of the wrapped action. |
| Collect project events | handles | Tool call finished | Only for an eligible event under a project span. A full queue can drop it. |
| Collect project events | emits | Log entry queued | A busy queue can drop a new entry. |
| Flush queued entries | handles | Log entry queued | When the writer consumes the batch. |
| Flush queued entries | uses | Record activity | For each project batch that reaches the writer. |
| Record activity | writes | Activity records | — |
| Inspect activity | reads | Activity records | — |
| Refresh editor feedback | handles | Document saved in VS Code | When the saved document belongs to a project with notes. |
| Schedule an editor check | uses | Check the project | The editor invokes check with executable rules disabled. |
| Schedule an editor check | handles | Document saved in VS Code | When the project is in scope and checkOnSave is enabled. VS Code debounces and invokes the CLI. |
| Watch the project | handles | Project files changed | When the watcher is running and the change is relevant to an indexed input. |

## Checks

Check assignment status while another run occupies the last writable checkout. The next writer waits. Closing one active writer makes the next one available without changing its saved task or creating an attempt.

After a rejected submission, inspect the attempt history. It records the reason without output references. A successful retry keeps the rejection. A failure to create the next stage rolls back publication.

To check a baseline, compare the visible files with the index. The baseline records the visible files. A separate `staged/baseline` reference preserves the index only when it differs from the visible tree and Git reports staged changes. Capturing the baseline leaves the original HEAD and index untouched.

For a detached assignment checkout, accepting a proposal advances HEAD before resetting the index. A failed mixed reset can leave HEAD ahead of the index. Inspect both before retrying.

Cancelling a run keeps its history. Only `stopslop workflow forget` removes the closed run and releases retained Git references. Log entries have no foreign key to a run and can survive the deletion. It cannot undo edits already applied to the project. Resetting local state also loses history and any unaccepted work that depends on it. Confirm which work is still in review first.

A run keeps the skill text selected at startup. Edit a project skill and compare the saved brief with a new catalog read in that checkout. Only the live definition changes. The catalog validates project tags against the built-in domain list. The assignment keeps its original tags. Clearing the embedding cache leaves exact filters available.

Open a project that has no local database. Checking which setup to offer leaves storage untouched. If several setup runs are active or awaiting review, the newest wins. Equal start times favor the last inserted row.

After an index refresh, check the exact path when opening plain text. An indexed `notes/fees.txt` can have no declarations. Its presence does not make `notes` an indexed file.

After a task passes, compare its position with the next pending task. The run uses its frozen task definitions even if a project override has since renamed a skill.

Open a graph and note a code link’s ID and line. Insert a blank line above the linked declaration and reopen the graph. The line moves while the link ID and graph revision stay the same. Restore the source to recover the original view.
