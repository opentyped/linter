---
template: process
directory: '.'
dependencies:
  files:
  - .stopslop/stopslop.spec
  - apps/mcp/src/reply/workflow.rs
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
  - domain/workflows/crates/workflow/src/database/history.rs
  - domain/workflows/crates/workflow/src/database/lifecycle.rs
  - domain/workflows/crates/workflow/src/database/stages.rs
  - domain/workflows/crates/workflow/src/inputs.rs
  - domain/workflows/crates/workflow/src/instruction.rs
  - domain/workflows/crates/workflow/src/library.rs
  - domain/workflows/crates/workflow/src/output.rs
  - domain/workflows/crates/workflow/src/question.rs
  - domain/workflows/crates/workflow/src/run/stage.rs
  - domain/workflows/crates/workflow/src/start.rs
  - domain/workflows/crates/workflow/src/submission.rs
  - domain/workflows/crates/workflow/src/verify.rs
  - domain/workflows/crates/workflow/src/verify/delivery.rs
reviewed:
  .stopslop/stopslop.spec: 70995cf826a53ec7
  apps/mcp/src/reply/workflow.rs: 3f11026e33b9858e
  apps/stopslop/src/cli/workflow/owner.rs: fb346069a6dcb384
  domain/workflows/crates/toolbox/Cargo.toml: 168701dafdc12dc8
  domain/workflows/crates/toolbox/src/activity.rs: bd58104f54840c74
  domain/workflows/crates/toolbox/src/reply.rs: 9bead073a7f3bfe1
  domain/workflows/crates/toolbox/src/search.rs: c0b07412e0182d7a
  domain/workflows/crates/workflow/Cargo.toml: d313c2cfca897d8f
  domain/workflows/crates/workflow/src/brief.rs: 0e576cb71e542fb8
  domain/workflows/crates/workflow/src/catalog.rs: 84346f813ac7cfbb
  domain/workflows/crates/workflow/src/claim.rs: 31c867395188c68c
  domain/workflows/crates/workflow/src/cleanup.rs: e482c493e3225021
  domain/workflows/crates/workflow/src/command.rs: 544639e556bcf58b
  domain/workflows/crates/workflow/src/consolidation.rs: 6af130eccf5d74e8
  domain/workflows/crates/workflow/src/database.rs: b75686e2db3c2449
  domain/workflows/crates/workflow/src/database/history.rs: 5ec7a815d5e20f7e
  domain/workflows/crates/workflow/src/database/lifecycle.rs: 7fe48941d9f8adf6
  domain/workflows/crates/workflow/src/database/stages.rs: c9fe2873e2713404
  domain/workflows/crates/workflow/src/inputs.rs: c23dc4b49616957c
  domain/workflows/crates/workflow/src/instruction.rs: dfcdc219d21d0d42
  domain/workflows/crates/workflow/src/library.rs: 4910fb273e26dbdc
  domain/workflows/crates/workflow/src/output.rs: c032ab4cdc3291bd
  domain/workflows/crates/workflow/src/question.rs: a94b0b1e1a00cad5
  domain/workflows/crates/workflow/src/run/stage.rs: 650187cef41554b6
  domain/workflows/crates/workflow/src/start.rs: 430235dc57e7521c
  domain/workflows/crates/workflow/src/submission.rs: 205e2aa49bb96387
  domain/workflows/crates/workflow/src/verify.rs: 51b5279e63378bd8
  domain/workflows/crates/workflow/src/verify/delivery.rs: d3cb2ccdf0578223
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
| Read guidance | `workflow` | Load the embedded folders by path. Merge project additions and overrides. Read task order from each group. |
| Save guidance | `workflow` | Publish one project definition. The owner decides whether to adopt a proposed convention. |
| Remove a project definition | `workflow` | Remove a local item. A built-in definition reappears when its override is removed. |
| Preview instructions | `workflow` | Resolve the selected stage without creating a run. The web preview uses the same output guide as the agent. |
| Start a run | `workflow` | Save a frozen plan and return the new run ID. A selected workflow and a usable Git checkout. After a timeout, check run history before retrying. The run may already exist. |
| Freeze the plan | `workflow` | Pin stages, definitions, mode, templates and the review policy. Older runs retain their original review steps. |
| Record the run | `workflow` | Commit the run and its first stage together. The baseline must exist. An insert failure rolls back the transaction. |
| List runs | `workflow` | Return local history summaries, most recent first. |
| Read run status | `workflow` | Rebuild assignments from the frozen schedule. Repeated tasks keep separate attempts by position. Later stages stay queued until opened. Failure to read a committed run does not undo its creation. |
| Inspect an assignment | `workflow` | Preview a task without claiming it. Report groups and first-stage blind groups receive no private request. |
| Claim an assignment | `workflow` | Reserve the work for one agent. A group that edits files keeps its own checkout across tasks, including read-only steps. |
| Submit task evidence | `workflow` | Check the task and position against the frozen assignment. Rejection leaves the task pending. A single group advances its stage in the transaction that accepts its last task. |
| Record approval | `workflow` | Record an explicit decision about the proposed change. A workflow cannot approve a policy change on behalf of the owner. |
| Consolidate a stage | `workflow` | The main agent reviews parallel contributions together or selects one alternative. Record the decision and the next step. |
| Inspect a diff | `workflow` | Compare changes for a run, a stage or an assignment without applying them. |
| Read an output | `workflow` | Check which results this assignment can see. MCP preserves Markdown and diffs. It formats structured data before paging. |
| Apply reviewed changes | `workflow` | Apply the reviewed snapshot to the working tree without staging. The owner must select the matching result of a finished full run awaiting review. A merge conflict stops application. |
| Cancel a run | `workflow` | Stop active work, release verified checkouts and keep run history. |
| Forget a run | `workflow` | Delete a closed run’s history and release its private Git references. The run must be closed and all checkouts released before it can be forgotten. |
| Compare guidance | `workflow` | Compare the project definition with the built-in version where one exists. |
| Read frozen instructions | `workflow` | Inspect the saved instructions for one stage of a run. |
| Report a tool result | `toolbox` | Record the duration and outcome of a call within its project scope. |
| Retain structured output | `workflow` | Write the serialized content once and return its digest and byte count. |
| Describe a patch | `workflow` | Record a Git range and its patch size so a reviewer can request the actual diff. |
| Run required checks | `workflow` | Check submitted files against the group scope. A coverage check also requires every file in scope. |
| Index project knowledge | `toolbox` | Refresh document, annotation and catalog vectors and return the count of new vectors. |

A reviewer can [trace a run through storage and cleanup](#/docs/documents/code/state) or [compare the available entry points](#/docs/documents/code/entry-points).

## Checks

Only ready groups need new agents. A reader can start while writers wait. The main agent claims the review after parallel groups finish. A single group advances on its final verified submission.

Use `desk/seat` as one case ID. Submit its current revision and then a stale revision in the same list. Expect a duplicate ID error. Reverse the rows and expect a stale revision error. Retry with only the current row.

A start can report an error after the run committed. Check history first. A failed cleanup can also leave a private Git reference without a run. If history is unavailable, pause before retrying. Applying an accepted change leaves it unstaged.

Try a task with the same skill assigned and preloaded. A project brief should contain it once. The search and save tools use the same fixed list of domains. Searching by tag lists every matching skill. A query ranks matches by meaning and text when the model is present and by text alone otherwise. Read the selected definition before relying on its example.

In a three-stage run, check that the third group sees the second stage’s published results. Use `workflow_inputs` to find an older result. Private outputs and discarded alternatives must stay hidden. A blind designer may see only the latest published requirements and their own work.

On a merge conflict, use `workflow_status` to find the lead review and `workflow_brief` to identify the paths. Resolve them in the review checkout. Resume `workflow_claim` with the same agent.

Change a group’s task order in a project override. Preview it and start a fresh run. Confirm the new order, then check that the old run kept its plan. A protected write still needs its approved proposal.
