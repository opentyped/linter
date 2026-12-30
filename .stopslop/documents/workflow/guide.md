---
template: process
directory: '.'
dependencies:
  files:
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
  domain/workflows/crates/workflow/src/brief.rs: 8d4f669b6454a886
  domain/workflows/crates/workflow/src/claim.rs: 67501c1049f4bc4d
  domain/workflows/crates/workflow/src/consolidation.rs: 294de77ba18552f3
  domain/workflows/crates/workflow/src/integration.rs: f2dfc281247475fe
  domain/workflows/crates/workflow/src/stage.rs: b5cb62a46282b122
  domain/workflows/crates/workflow/src/submission.rs: f35291fe17c1a990
  domain/workflows/crates/workflow/src/task.rs: c8046ffdbc717086
  domain/workflows/crates/workflow/src/workflow.rs: df444f2865fb3c9a
  domain/workflows/workflow/workflows: 3c8bb1ddb156a5d9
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
| Model a saved Goal as relationships and application flows | `knowledge` |
| Verify a complete browser journey | `ui` |
| Change behavior or fix a bug | `design` |
| Improve structure while preserving behavior | `refactor` |
| Decide which capabilities justify their cost | `scope` |
| Identify reusable operations and their owners | `packages` |
| Review and shorten documents | `docs` |

Ask before setup. Run prerequisites first. Use `plan` for a proposal without edits or `refactor` in `review` mode for assessment. Start a separate full run for authorized changes.

Name the target graph when requesting `knowledge`. The default is `main`. Design one decision at a time. Two readers work from the same brief in isolation. Compare their cases with the original wording, resolve any material conflict with the owner, then link procedures to evidence and code. Replay the cases and inspect the working YAML diff. Save named revisions outside the workflow. A workflow coordinates agents. A flow describes the application they are designing.

### Write a task

Finish “The caller gets ___.” Split independent deliverables. Keep evidence with its result. Take the first match.

1. **change** persists edits to code, policy, tests, documents or annotations.
2. **design** proposes or selects a future state.
3. **evaluate** judges against a criterion.
4. **describe** establishes facts or obligations.

Measuring latency describes. Judging the budget evaluates. Choosing a fix designs. Applying it changes.

Give the task a short action title such as “Trace dependencies”. Keep the task ID stable. Specify when to act, the goal, steps, limits and skills. Omit tool names. Define each output’s purpose, type, checks and optionality. Give data a schema. End with **Deliverable** and **Check** bullets. Give a worked example with **Input** (a relative path in backticks), **Action** and observable **Result**. Hide the result and retry.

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
2. Preview the stage and its groups. Start the run to freeze the request, definitions and Git-visible edits. Assign one agent per group. **Project files** gives writers isolated checkouts and readers a shared clean checkout. **Shared results** gives the request and previous handoffs without a checkout.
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