---
template: process
directory: '.'
dependencies:
  files:
  - apps/stopslop/ui/src/_components/studio/editor.tsx
  - apps/stopslop/ui/src/_components/studio/runs.tsx
  - domain/workflows/crates/workflow/src/brief.rs
  - domain/workflows/crates/workflow/src/claim.rs
  - domain/workflows/crates/workflow/src/consolidation.rs
  - domain/workflows/crates/workflow/src/integration.rs
  - domain/workflows/crates/workflow/src/stage.rs
  - domain/workflows/crates/workflow/src/submission.rs
  - domain/workflows/crates/workflow/src/task.rs
  - domain/workflows/crates/workflow/src/workflow.rs
  directories:
  - domain/workflows/workflow/workflows
reviewed:
  apps/stopslop/ui/src/_components/studio/editor.tsx: 54a270c2c4137373
  apps/stopslop/ui/src/_components/studio/runs.tsx: db0faf2b6967808c
  domain/workflows/crates/workflow/src/brief.rs: 8d4f669b6454a886
  domain/workflows/crates/workflow/src/claim.rs: 67501c1049f4bc4d
  domain/workflows/crates/workflow/src/consolidation.rs: 294de77ba18552f3
  domain/workflows/crates/workflow/src/integration.rs: df94007bbf5375ca
  domain/workflows/crates/workflow/src/stage.rs: b5cb62a46282b122
  domain/workflows/crates/workflow/src/submission.rs: f35291fe17c1a990
  domain/workflows/crates/workflow/src/task.rs: 3f01e81f6db64c6a
  domain/workflows/crates/workflow/src/workflow.rs: df444f2865fb3c9a
  domain/workflows/workflow/workflows: df9d21cd552ad63d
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
| Decide which capabilities justify their cost | `scope` |
| Identify reusable operations and their owners | `packages` |
| Review and shorten documents | `docs` |

Confirm setup first. Use `plan` for proposals or `refactor` in `review` mode for assessment. Authorized edits need a full run.

Start `knowledge` with one question and the relevant Goal passages. Name the graph if you know it. Run `plan` to list gaps or `full` to edit and verify the design. Give two readers the same brief before showing them the existing models. Compare their predictions with an ordinary case and an exception. Choose the graph and its ontology before adding facts.

Connect the supported claims. Choose a short overview. Store each process independently. Point each step to a named entity in a graph. A flow can cross graphs and ontologies. Replay every scenario of each flow visiting the chosen graph. Ask a fresh reader to explain the result. Inspect the separate ontology, graph and flow files in the diff. Copying a graph leaves flow references alone. Save named revisions outside the workflow.

### Write a task

Finish “The caller gets ___.” Split independent deliverables. Keep evidence with its result. Take the first match.

1. **change** persists edits to code, policy, tests, documents or annotations.
2. **design** proposes or selects a future state.
3. **evaluate** judges against a criterion.
4. **describe** establishes facts or obligations.

Measuring latency describes. Judging the budget evaluates. Choosing a fix designs. Applying it changes.

Give the task a short action title such as “Trace dependencies”. Keep the task ID stable. Specify when to act, the goal, steps, limits and skills. Omit tool names. Define each output’s purpose, type, checks and optionality. Give data a schema. Prefer a single value or a table with one decision per row. Keep a field only if someone uses it to act or verify the result. End with **Deliverable** and **Check** bullets. Give a worked example with **Input** (a relative path in backticks), **Action** and observable **Result**. For a table, show a realistic row below **Result** with a pipe at each edge. Hide the result and retry.

### Write a skill

Finish “I can decide ___.” Split independent decisions. Keep each principle, reason and example together. Use the first match.

| Group | Decision | Example |
| --- | --- | --- |
| process | How to work | Choose a validation library |
| purpose | What the caller is owed | Require a checksum |
| representation | How to express meaning | Encode it as hex |
| structure | Who owns the decision | Validate at upload |
| behavior | What happens at runtime | Reject a mismatch |

### Coordinate a run

1. Read the Goal. Confirm obligations, exclusions and uncertainties. A removal note asks which behavior must survive.
2. Use **Workflows** to preview tasks and save definitions. Saving never starts a run. Once the owner chooses a workflow, the agent starts it through MCP, freezing the request, definitions and Git-visible edits. Follow progress in **Runs**. Assign one agent per group. **Project files** gives writers isolated checkouts and readers a shared clean checkout. **Shared results** gives the request and previous handoffs without a checkout.
3. Use **Brief only** for fresh designers. Give them only the latest published requirements, assigned tasks and skills. Before opening source, derive domains, concepts, dependencies, signatures and examples. Freeze both designs before comparing the same addition and removal. Changed requirements require a fresh run linked by `previous_run`.
4. Submit named outputs at the current position. Explain optional omissions. Leave edits in the checkout for capture. Rejected evidence keeps the task pending.
5. Stopslop adds `evaluate/consolidation` to each stage. The runner assigns a separate agent to review every group’s outputs, omissions and diff. **Combine** keeps all contributions. **Compare** keeps one alternative. Resolve conflicts, verify the result and record the decision, action and next step.
6. Later stages use the verified snapshot and shared outputs. Each group’s `publish` list limits what it shares. Blind designers receive only the requirements brief. Review each stage diff. Applying the final snapshot keeps the index intact and rechecks changed documents and notes against the merged files.

## Checks

- **Discovery** — Reconcile every folder with an obligation. Match skills to behavior. Prove each problem with a source, trigger, consequence and counterexample check.
- **UI** — Complete the primary journey. Exercise deep links, back, empty states, errors and narrow widths.
- **Packages** — Cover every file and signature. Group extraction notes by `std/<concept>` or `external/<domain>`. Link new notes to the run. Preserve reused IDs and origins. Test compatibility before an authorized move.
- **Scope** — Count shared costs once. Only the owner approves Goal changes. Deletion requires separate consent.
- **Changes** — Review signatures against the Goal. Remove incidental edits. Verify policy, examples, deep public-path tests and clean removal. Resolve stale documents. Report earlier failures, skipped checks and remaining uncertainty.