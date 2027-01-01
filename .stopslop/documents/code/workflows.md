---
template: process
directory: '.'
dependencies:
  files:
  - .stopslop/stopslop.spec
  - apps/stopslop/src/cli/workflow/owner.rs
  - domain/workflows/crates/toolbox/Cargo.toml
  - domain/workflows/crates/toolbox/src/activity.rs
  - domain/workflows/crates/toolbox/src/search.rs
  - domain/workflows/crates/workflow/Cargo.toml
  - domain/workflows/crates/workflow/src/catalog.rs
  - domain/workflows/crates/workflow/src/claim.rs
  - domain/workflows/crates/workflow/src/cleanup.rs
  - domain/workflows/crates/workflow/src/command.rs
  - domain/workflows/crates/workflow/src/consolidation.rs
  - domain/workflows/crates/workflow/src/database.rs
  - domain/workflows/crates/workflow/src/database/lifecycle.rs
  - domain/workflows/crates/workflow/src/instruction.rs
  - domain/workflows/crates/workflow/src/library.rs
  - domain/workflows/crates/workflow/src/output.rs
  - domain/workflows/crates/workflow/src/question.rs
  - domain/workflows/crates/workflow/src/start.rs
  - domain/workflows/crates/workflow/src/submission.rs
  - domain/workflows/crates/workflow/src/verify.rs
reviewed:
  .stopslop/stopslop.spec: 70995cf826a53ec7
  apps/stopslop/src/cli/workflow/owner.rs: fb346069a6dcb384
  domain/workflows/crates/toolbox/Cargo.toml: 168701dafdc12dc8
  domain/workflows/crates/toolbox/src/activity.rs: 812dc43a44a91049
  domain/workflows/crates/toolbox/src/search.rs: c0b07412e0182d7a
  domain/workflows/crates/workflow/Cargo.toml: d313c2cfca897d8f
  domain/workflows/crates/workflow/src/catalog.rs: 0a74af440da751c4
  domain/workflows/crates/workflow/src/claim.rs: 7f17c4920465ddd0
  domain/workflows/crates/workflow/src/cleanup.rs: 6f9cd15e4112cd17
  domain/workflows/crates/workflow/src/command.rs: e70ef9f231c1058a
  domain/workflows/crates/workflow/src/consolidation.rs: 294de77ba18552f3
  domain/workflows/crates/workflow/src/database.rs: e6536f73c1622bc7
  domain/workflows/crates/workflow/src/database/lifecycle.rs: e4ffab137c9a6d75
  domain/workflows/crates/workflow/src/instruction.rs: a5e627948909c5b1
  domain/workflows/crates/workflow/src/library.rs: 91b5f85a5902e299
  domain/workflows/crates/workflow/src/output.rs: cd5d1d12d4372073
  domain/workflows/crates/workflow/src/question.rs: acc9666a7cd221c8
  domain/workflows/crates/workflow/src/start.rs: 372e850e979ccb5f
  domain/workflows/crates/workflow/src/submission.rs: f35291fe17c1a990
  domain/workflows/crates/workflow/src/verify.rs: 49b3453db807bca1
---
# What survives a workflow change?

## Steps

Agents receive a frozen assignment and its expected outputs. The owner reviews the diff and decides whether to apply it through the UI or CLI. Check the operation that creates state before deciding what can be retried.

### Packages

| Package | Responsibility |
| --- | --- |
| `toolbox` | Dispatch tools in the correct project or assignment and record activity. |
| `workflow` | Manage assignments, submissions, snapshots and review decisions. |

### Behavior

| Operation | Implementation | Result and limits |
| --- | --- | --- |
| Initialize a project | `workflow` | Prepare project storage and ignore disposable runtime state. |
| Find guidance | `workflow` | Rank skills, tasks and workflows for a specific need. |
| Read guidance | `workflow` | Resolve built-in definitions with project additions and full overrides. |
| Save guidance | `workflow` | Publish one project definition. The owner decides whether to adopt a proposed convention. |
| Remove a project definition | `workflow` | Remove a local item. A built-in definition reappears when its override is removed. |
| Preview instructions | `workflow` | Show the selected stage and task instructions without creating a run. |
| Start a run | `workflow` | Save a frozen plan and return the new run ID. A selected workflow and a usable Git checkout. After a timeout, check run history before retrying. The run may already exist. |
| Freeze the plan | `workflow` | Pin the selected stages, definitions, mode and templates for this run. |
| Record the run | `workflow` | Commit the run and its first stage together. The baseline must exist. An insert failure rolls back the transaction. |
| List runs | `workflow` | Return local history summaries, most recent first. |
| Read run status | `workflow` | Return saved stages and assignment states. The run must exist. Failure to read a committed run does not undo its creation. |
| Inspect an assignment | `workflow` | Read a group or coordinator brief without claiming it. |
| Claim an assignment | `workflow` | Reserve the requested work and return the permitted context. Only project work that needs files should receive a checkout. |
| Submit task evidence | `workflow` | Validate a task response and record the verification result. The task and assignment must match. A rejected submission cannot advance the group. |
| Record approval | `workflow` | Record an explicit decision about the proposed change. A workflow cannot approve a policy change on behalf of the owner. |
| Consolidate a stage | `workflow` | Reconcile published contributions into a stage snapshot and a handoff for review or the next stage. |
| Inspect a diff | `workflow` | Compare changes for a run, a stage or an assignment without applying them. |
| Read an output | `workflow` | Page through stored JSON or patch content. |
| Apply reviewed changes | `workflow` | Apply the reviewed snapshot to the working tree without staging. The owner must select the matching result of a finished full run awaiting review. A merge conflict stops application. |
| Cancel a run | `workflow` | Stop active work, release verified checkouts and keep run history. |
| Forget a run | `workflow` | Delete a closed run’s history and release its private Git references. The run must be closed and all checkouts released before it can be forgotten. |
| Compare guidance | `workflow` | Compare the project definition with the built-in version where one exists. |
| Read frozen instructions | `workflow` | Inspect the saved instructions for one stage of a run. |
| Report a tool result | `toolbox` | Record the duration and outcome of a call within its project scope. |
| Retain structured output | `workflow` | Write the serialized content once and return its digest and byte count. |
| Describe a patch | `workflow` | Record a Git range and its patch size so a reviewer can request the actual diff. |
| Run required checks | `workflow` | Evaluate the declared checks against the submitted snapshot. |
| Index project knowledge | `toolbox` | Refresh document, annotation and catalog vectors and return the count of new vectors. |

A reviewer can [trace a run through storage and cleanup](#/docs/documents/code/state) or [compare the available entry points](#/docs/documents/code/entry-points).

## Checks

A start can report an error after the run committed. Check history first. A failed cleanup can also leave a private Git reference without a run. If history is unavailable, pause before retrying. Applying an accepted change leaves it unstaged.

Try a task with the same skill assigned and preloaded. A project brief should contain it once. The search and save tools use the same fixed list of domains. Searching by tag lists every matching skill. A query ranks matches by meaning and text when the model is present and by text alone otherwise. Read the selected definition before relying on its example.

Give a blind design group a revised requirements brief. Its inputs should contain the latest published brief alone. A regular group still receives each eligible output under its stage, group and task name.
