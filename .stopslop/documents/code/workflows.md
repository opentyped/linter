---
template: process
directory: '.'
dependencies:
  files:
  - .stopslop/stopslop.spec
  - apps/stopslop/src/cli/workflow/owner.rs
  - domain/workflows/crates/toolbox/Cargo.toml
  - domain/workflows/crates/toolbox/src/activity.rs
  - domain/workflows/crates/toolbox/src/reply.rs
  - domain/workflows/crates/toolbox/src/search.rs
  - domain/workflows/crates/workflow/Cargo.toml
  - domain/workflows/crates/workflow/src/brief.rs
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
  domain/workflows/crates/toolbox/src/activity.rs: bd58104f54840c74
  domain/workflows/crates/toolbox/src/reply.rs: 9bead073a7f3bfe1
  domain/workflows/crates/toolbox/src/search.rs: c0b07412e0182d7a
  domain/workflows/crates/workflow/Cargo.toml: d313c2cfca897d8f
  domain/workflows/crates/workflow/src/brief.rs: e8e8ee4fbb74812a
  domain/workflows/crates/workflow/src/catalog.rs: 0a74af440da751c4
  domain/workflows/crates/workflow/src/claim.rs: 369ad403fadce6a8
  domain/workflows/crates/workflow/src/cleanup.rs: 6f9cd15e4112cd17
  domain/workflows/crates/workflow/src/command.rs: 4227d5b210bf67f6
  domain/workflows/crates/workflow/src/consolidation.rs: 294de77ba18552f3
  domain/workflows/crates/workflow/src/database.rs: 75d5552bc529df49
  domain/workflows/crates/workflow/src/database/lifecycle.rs: 7fe48941d9f8adf6
  domain/workflows/crates/workflow/src/instruction.rs: 4e6eeed84e511620
  domain/workflows/crates/workflow/src/library.rs: 5b0da1d4de9243b1
  domain/workflows/crates/workflow/src/output.rs: 4f84180afcb5c1ae
  domain/workflows/crates/workflow/src/question.rs: 510c957973f2b94b
  domain/workflows/crates/workflow/src/start.rs: 372e850e979ccb5f
  domain/workflows/crates/workflow/src/submission.rs: c22aca61a6282835
  domain/workflows/crates/workflow/src/verify.rs: 1479f16c9b148fa6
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
| Preview instructions | `workflow` | Resolve the selected stage without creating a run. The web preview uses the same output guide as the agent. |
| Start a run | `workflow` | Save a frozen plan and return the new run ID. A selected workflow and a usable Git checkout. After a timeout, check run history before retrying. The run may already exist. |
| Freeze the plan | `workflow` | Pin stages, definitions, mode, templates and the review policy. Older runs retain their original review steps. |
| Record the run | `workflow` | Commit the run and its first stage together. The baseline must exist. An insert failure rolls back the transaction. |
| List runs | `workflow` | Return local history summaries, most recent first. |
| Read run status | `workflow` | Return saved stages and assignment states. The run must exist. Failure to read a committed run does not undo its creation. |
| Inspect an assignment | `workflow` | Preview a task without claiming it. Report groups and first-stage blind groups receive no private request. |
| Claim an assignment | `workflow` | Reserve the requested work and return the permitted context. Only project work that needs files should receive a checkout. |
| Submit task evidence | `workflow` | Check the task and position. A rejected submission leaves the task pending. The final accepted task of a single group advances its stage in the same transaction. |
| Record approval | `workflow` | Record an explicit decision about the proposed change. A workflow cannot approve a policy change on behalf of the owner. |
| Consolidate a stage | `workflow` | The main agent reviews parallel contributions together or selects one alternative. Record the decision and the next step. |
| Inspect a diff | `workflow` | Compare changes for a run, a stage or an assignment without applying them. |
| Read an output | `workflow` | Check which results this assignment can see. MCP formats structured results before paging. Patch pages preserve the diff. |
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

In a three-stage run, check that the third group sees the second stage’s published results. Use `workflow_inputs` to find an older result. Private outputs and discarded alternatives must stay hidden. A blind designer may see only the latest published requirements and their own work.

On a merge conflict, use `workflow_status` to find the lead review and `workflow_brief` to identify the paths. Resolve them in the review checkout. Resume `workflow_claim` with the same agent.
