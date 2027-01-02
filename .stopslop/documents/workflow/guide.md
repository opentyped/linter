---
template: process
directory: '.'
dependencies:
  files:
  - apps/mcp/src/reply/workflow.rs
  - apps/stopslop/src/api/routes/run/instructions.rs
  - apps/stopslop/ui/src/_components/studio/editor.tsx
  - apps/stopslop/ui/src/_components/studio/fields.tsx
  - apps/stopslop/ui/src/_components/studio/library.tsx
  - apps/stopslop/ui/src/_components/studio/picker.tsx
  - apps/stopslop/ui/src/_components/studio/runs.tsx
  - apps/stopslop/ui/src/_components/studio/runs/instructions.tsx
  - apps/stopslop/ui/src/_components/studio/runs/review.tsx
  - apps/stopslop/ui/src/_components/studio/runs/stage.tsx
  - apps/stopslop/ui/src/_components/studio/search.tsx
  - domain/workflows/crates/toolbox/src/reply.rs
  - domain/workflows/crates/workflow/src/brief.rs
  - domain/workflows/crates/workflow/src/claim.rs
  - domain/workflows/crates/workflow/src/consolidation.rs
  - domain/workflows/crates/workflow/src/database/assignments.rs
  - domain/workflows/crates/workflow/src/integration.rs
  - domain/workflows/crates/workflow/src/stage.rs
  - domain/workflows/crates/workflow/src/submission.rs
  - domain/workflows/crates/workflow/src/task.rs
  - domain/workflows/crates/workflow/src/verify/graph.rs
  - domain/workflows/crates/workflow/src/workflow.rs
  directories:
  - domain/workflows/workflow/workflows
reviewed:
  apps/mcp/src/reply/workflow.rs: 3f11026e33b9858e
  apps/stopslop/src/api/routes/run/instructions.rs: 367a5831603fd385
  apps/stopslop/ui/src/_components/studio/editor.tsx: 1e7aed9a80e9d47d
  apps/stopslop/ui/src/_components/studio/fields.tsx: ce96b0fe326cb82d
  apps/stopslop/ui/src/_components/studio/library.tsx: 7a3923ddc0d946f0
  apps/stopslop/ui/src/_components/studio/picker.tsx: f63c16246916bfcb
  apps/stopslop/ui/src/_components/studio/runs.tsx: 1d0152c2ee0df3b3
  apps/stopslop/ui/src/_components/studio/runs/instructions.tsx: 6ed3c8618778b75e
  apps/stopslop/ui/src/_components/studio/runs/review.tsx: 333d4134d6e9f108
  apps/stopslop/ui/src/_components/studio/runs/stage.tsx: 58788e1419800da8
  apps/stopslop/ui/src/_components/studio/search.tsx: c41c1caee715de65
  domain/workflows/crates/toolbox/src/reply.rs: 9bead073a7f3bfe1
  domain/workflows/crates/workflow/src/brief.rs: 0e576cb71e542fb8
  domain/workflows/crates/workflow/src/claim.rs: 31c867395188c68c
  domain/workflows/crates/workflow/src/consolidation.rs: 6af130eccf5d74e8
  domain/workflows/crates/workflow/src/database/assignments.rs: ad000387935b83ba
  domain/workflows/crates/workflow/src/integration.rs: 2ed5e5c5a8cedadc
  domain/workflows/crates/workflow/src/stage.rs: 95cffa1b3e981ef6
  domain/workflows/crates/workflow/src/submission.rs: 205e2aa49bb96387
  domain/workflows/crates/workflow/src/task.rs: 3c702b25d8bb4662
  domain/workflows/crates/workflow/src/verify/graph.rs: d4dc90c3d1bc92c1
  domain/workflows/crates/workflow/src/workflow.rs: "3e69032504636708"
  domain/workflows/workflow/workflows: 76f496f276f8dbe2
---
# Choosing and running a workflow

A workflow delivers one outcome. Each stage has a short title, a sentence describing its purpose and a stable ID. Its groups share one starting snapshot. One agent completes a group’s tasks in order. A task defines evidence. A skill teaches a decision. A project group receives its task skills and the skills marked **Preload** at the start of the run. A blind or report group receives only the skills its tasks name.

## Steps

### Choose the outcome

| Outcome | Workflow |
| --- | --- |
| Agree on a new project’s Goal and rules | `start_new` |
| Introduce checks on existing code | `start_existing` |
| Find reproducible problems across the project | `discovery` |
| Build or expand a graph and its flows from the Goal | `knowledge` |
| Verify a complete browser journey | `ui` |
| Change behavior or fix a bug | `design` |
| Improve structure while preserving behavior | `refactor` |
| Decide which private functions belong on a type | `private_functions` |
| Decide which capabilities justify their cost | `scope` |
| Identify reusable operations and their owners | `packages` |
| Review and shorten documents | `docs` |

Confirm setup first. Use `plan` for proposals or `refactor` in `review` mode for assessment. Authorized edits need a full run.

Run `stopslop workflow start private_functions --mode plan "Inspect private functions in src/import/fields.ts"` to inspect a file or package. Compare the inventory with the source. Every private or restricted function needs one decision. Move it to an existing type, extract a type with a clear guarantee, inline a forwarding step or keep the function. If a reader cannot explain what a new type owns, revisit the decision before starting a full run.

Start `knowledge` with one question and the relevant Goal passages. Name the graph if you know it. Run `plan` to list gaps or `full` to edit and verify the design. Give two readers the same brief before showing them the existing models. Compare their predictions with an ordinary case and an exception. Choose the graph and its ontology before adding relationships.

Connect the supported claims. Choose a short overview. Store each process independently. Point each step to a named entity in a graph. A flow can cross graphs and ontologies. Replay every scenario of each flow visiting the chosen graph. The flow check uses the published overview. The final review checks the outcomes against the last edited revision. A read-only review leaves that revision in place. Ask a fresh reader to explain the result. Inspect the separate ontology, graph and flow files in the diff. Copying a graph leaves flow references alone. Save named revisions outside the workflow.

### Write a task

Choose an ID, write the task and reference it from the group that needs it. A new task needs no change to the runner. To override a built-in, open **Compare with built-in** and copy the editable definition. List tasks in the order the group should run them. Protected changes still need approval. Preview the workflow before starting a new run.

Finish “The caller gets ___.” Split independent deliverables. Keep evidence with its result. Take the first match.

1. **change** persists edits to code, policy, tests, documents or annotations.
2. **design** proposes or selects a future state.
3. **evaluate** judges against a criterion.
4. **describe** establishes current behavior or obligations.

Measuring latency describes. Judging the budget evaluates. Choosing a fix designs. Applying it changes.

Give the task a short action title such as “Trace dependencies”. Keep the task ID stable. Specify when to act, the goal, steps, limits and skills. Omit tool names. Ask for the shortest answer the next person can use. End with **Deliverable** and **Check** bullets. Give a worked example with **Input** (a relative path in backticks), **Action** and observable **Result**. For a table, show a realistic row below **Result** with a pipe at each edge. Hide the result and retry.

Use `text` for a short Markdown answer. A task that checks compliance can ask for one sentence and let Stopslop record the architecture findings.

```yaml
outputs:
  enforcement:
    type: text
    description: Summarize the scope and results of the checks and explain any gaps in coverage.
    verify: [architecture]
```

An agent might write “The checkout rules passed for the API, but the worker directory is outside their scope.” A blank answer fails. Use `data` with a schema only when a check or another tool reads specific fields. Stopslop captures patch contents itself.

Search for skills using the task’s decision and failure case. In the task editor, filter by tag, then search by intent. Read the matches. Attach the few lessons needed to judge the deliverable. For example, a lost reply needs retry guidance. Competing writes also need a locking decision. Use a project search for extra topics that only arise in some assignments.

Preview the task in its workflow. In isolated groups, include every essential lesson by ID. Review project overrides of those lessons for clues that would give away the existing solution.

### Write a skill

The [skill review notes](#/docs/documents/workflow/skill-notes) explain the examples and decisions behind the catalog.

Finish “I can decide ___.” Split independent decisions. Keep each principle, reason and example together. Use the first match.

| Group | Decision | Example |
| --- | --- | --- |
| process | How to work | Choose a validation library |
| purpose | What the caller is owed | Require a checksum |
| representation | How to express meaning | Encode it as hex |
| structure | Who owns the decision | Validate at upload |
| behavior | What happens at runtime | Reject a mismatch |
| storage | How stored changes stay consistent | Save the upload and its processing job together |

Search by intent and domain before adding a lesson. Extend a close match if it teaches the same decision. Write a short title, say when to use the skill and show a concrete input, action and expected result. The example should stand on its own.

#### Choose skill domains

A skill’s ID tells you where it lives. Its tags tell you which problems it helps solve. Choose the most specific applicable domains in **Skill tags**. The list is fixed. Each domain must cover at least two skills, including after a project override.

For example, saving an order and scheduling a job together belongs to `database` and `workers`. Put `SKIP LOCKED` in the example so a reader can search for it directly.

| Domain | When to use it |
| --- | --- |
| `api` | Define the operations, inputs, outputs and errors a caller can rely on. |
| `architecture` | Choose layers, ownership and permitted dependencies. |
| `database` | Design tables, queries, migrations and transactions. |
| `deployment` | Configure, release and run an application. |
| `documentation` | Explain a decision or demonstrate a package to a new reader. |
| `domain` | Model business concepts, rules and state changes. |
| `general` | Apply a practice across the project, such as finding guidance or naming operations. |
| `knowledge-graph` | Define an ontology, connect evidence or check a flow. |
| `packages` | Choose dependencies and design reusable modules. |
| `refactoring` | Change or remove code while preserving required behavior. |
| `reliability` | Handle failures, competing writes, overload and recovery. |
| `requirements` | Agree on goals, user outcomes and scope. |
| `review` | Inspect a change and verify a finding. |
| `testing` | Choose scenarios and check observable results. |
| `transport` | Deliver a request, map a response or reuse a service across protocols. |
| `ui` | Design screens, components and browser interactions. |
| `workers` | Schedule jobs and handle retries and delivery. |

### Coordinate a run

1. Read the Goal. Confirm obligations, exclusions and uncertainties. A removal note asks which behavior must survive.
2. Preview and edit definitions in **Workflows**. When the owner selects a workflow, the agent starts it through MCP. The run freezes the request, definitions and Git-visible edits. Check `workflow_status` for ready groups. Assign one agent per ready group. Run them in parallel and keep each group’s tasks in order. Three writers can hold private checkouts across the project. Readers can still start. Check status again after a writer finishes. If a submission loses a race, read the current position before doing more work. **Project files** gives writers isolated checkouts and readers a shared clean checkout. **Shared results** gives a delegate published inputs without a checkout.
3. Use **Brief only** for fresh designers. Give them only the latest published requirements, assigned tasks and skills. Before opening source, derive domains, concepts, dependencies, signatures and examples. Freeze both designs before comparing the same addition and removal. Changed requirements require a fresh run linked by `previous_run`.
4. Submit named outputs at the current position. Explain optional omissions. Edit only during a task that permits writes. Leave changes in the assigned checkout for capture. For coverage, list every tracked path in the group’s scope once. An empty scope includes the whole snapshot. Rejected evidence keeps the task pending.
5. A single group advances when its last task passes. After parallel groups finish, the main agent claims the lead review. With **Compare**, choose a proposal when claiming. With **Combine**, review the integrated contributions and resolve conflicts. Record the decision and next step with `workflow_consolidate`. Older saved runs retain their original review steps.
6. The next brief lists results from the preceding completed stage and earlier tasks in its own group. To find an older result, search `workflow_inputs` by name and pass its numeric ID to `workflow_output`. For a long result, request the next page with the returned offset. Selection, each group’s `publish` list and blind access still apply. Review the final diff before applying. Application keeps the index intact and checks documents and notes against the merged files.

### Review a run

**Runs** opens on the current stage. Check its task and blocker first. **Agent instructions** shows the Markdown returned by `workflow_claim` or `workflow_brief`. Opening a ready task leaves it unclaimed. After a claim, use **Refresh status** to see its checkout. **Copy Markdown** includes the entire message. The agent can request a worked example or a named skill separately.

Use **Instructions** to browse the frozen tasks. A completed task shows the recorded message when available. If no message was recorded, **Task preview** shows the frozen definition. The preview and its copy describe the same required fields. Expand **Tasks and results** to see checks. When an agent resumes, the old blocker moves to **Previous attempts**. If the latest submission was rejected, the task shows the reason. **Run details** holds the ID, timestamps and baseline. **Run diff** opens the patch. Switch to **Files** to scan changed paths. Use **Review and apply** to review the full patch before accepting it.

## Checks

For a long or completed run, use `workflow_status` with the run ID and `details=true` to recover the full request and all stages. Read an individual result with `workflow_output`.

- **Discovery** — Reconcile every folder with an obligation. Match skills to behavior. Prove each problem with a source, trigger, consequence and counterexample check.
- **UI** — Complete the primary journey. Exercise deep links, back, empty states, errors and narrow widths.
- **Packages** — Cover every file and signature. Group extraction notes by `std/<concept>` or `external/<domain>`. Link new notes to the run. Preserve reused IDs and origins. Test compatibility before an authorized move.
- **Scope** — Count shared costs once. Only the owner approves Goal changes. Deletion requires separate consent.
- **Changes** — Review signatures against the Goal. Remove incidental edits. Verify policy, examples, deep public-path tests and clean removal. Resolve stale documents. Report earlier failures, skipped checks and remaining uncertainty.