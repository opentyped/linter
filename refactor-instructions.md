# Instructions received from the `refactor` workflow

Captured on 2026-12-31 from run `134276814109434` (mode `full`, baseline `a4dd218e`).
Everything in a quote block or code block is verbatim from the server. Nothing was claimed or submitted.

## 1. Server instructions (as delivered to the agent, truncated by the host)

> Stopslop helps people and agents find code, enforce project rules and guide changes.
>
> Choose the job with the user
> - A tool answers a specific question. A workflow coordinates a longer job. Each stage assigns tasks, and each task brings the skills needed to do it.
> - For workflow choices, call catalog_read(kind="workflow"). Give the project's names and one outcome each. Include custom workflows. Recommend a match and wait for the user to choose before starting. Never start, resume or switch workflows on your own.
> - For a direct request such as locating a function or opening the UI, use the relevant tool directly.
>
> Tools
> - With --anywhere, pass the absolute project root as `directory`. Use workflow_claim or call workflow_brief for an already claimed assignment. Then pass only `assignment` on project tools to use its checkout.
> - Read the project Goal with docs_read(id="goal"). Use purpose/goal to create or revisit it. Confirm the big picture with the owner before drafting individual requirements.
> - For a project tour, list knowledge_graphs and use knowledge_read(graph=…, summary=true, overview=true). Follow a claim with focus for its evidence, flows and code. If the overview is empty, read the Goal. Offer the knowledge workflow to build or expand the graph. During blind design keep graphs and code closed until both independent readings are complete.
> - Find feedback with knowledge_notes(graph=…, author="user"). Reply on the same concept, relationship or flow step with knowledge_note. Keep discussion separate from evidence. Use knowledge_manage to create, copy or save a revision. Ask before restoring over a working graph. Saved versions are read-only.
> - Start Design with ontology_read. Reuse or define a vocabulary with ontology_save. Check parent terms with knowledge_senses. Create a named graph with its purpose and one ontology via knowledge_manage. Declare its entities and cite relationships with knowledge_save. Attach code with knowledge_link.
> - Use knowledge_evaluate to check which rules apply. Use flows_read to see what happens next. Flows are independent. In flows_save, point each step to node {graph, entity}. Put decisions in branches. Try a scenario with flows_run and check the implementation separately.
> - Find code with code_search or browse signatures with code_outline. Pass targets to code_expand for source or code_impact for consumers.
> - Inspect layers with arch_overview, edges with arch_dependencies and rule definitions with arch_rules. Run arch_check for findings.
> - Search guidance by meaning with docs_search and source notes with annotations_search. Search uses local embeddings when available and text otherwise.
> - Open or save a document with docs_read or docs_save. Use docs_templates_read with compare to review a template before editing it. Deleting an override restores the built-in. Manage notes with annotations_read, annotations_save and annotations_delete.
> - With project access, start each task by searching for the outcome and a likely failure. Try catalog_search(kind="skill", query="a job is missing after checkout"). Use catalog_search(tag="database") to list a topic or add query to rank only that topic. Read relevant skills in full with catalog_read. Blind and report-only assignments use their supplied lessons only.
> - Find tasks and workflows by purpose with catalog_search. Use catalog_save for complete definitions. A project definition overrides a built-in with the same ID.
> - Open the project dashboard with ui_start and share its URL.
>
> Running a chosen workflow
> - Start with workflow_start or resume with workflow_status. Use plan for read-only planning or refactor in review mode for architectural assessment. Built-in definitions are available after stopslop init. Project additions and overrides live under .stopslop.
> - Each stage starts at one snapshot. Delegate ready groups in parallel to distinct agents. Inspect a group with workflow_brief. Use workflow_claim for its instructions, input references and checkout. Run one group's tasks in order.
> - For an independent delegate, have the trusted harness claim … [truncated]

## 2. Tool descriptions that steer a run

> **workflow_start** — Start a workflow the user selected. Present choices from `catalog_read` with kind workflow and wait for a choice. Include the request and constraints. The run freezes definitions and the Git baseline. Delegate only ready assignments.

> **workflow_status** — Resume a run by ID or omit run for the latest. Inspect stages, assignment IDs, attempts and output IDs. Give each ready group and coordinator a separate agent. Ask the owner to approve proposals and apply the final result in the UI or CLI.

> **workflow_brief** — Read the current task, instructions, skills, scope and output contracts without claiming work. For blind assignments use a fresh agent with only the brief. If approval is required, show the proposal to the owner and wait.

> **workflow_claim** — Claim a ready assignment or resume with the same agent. Follow the returned brief. Work only in the assigned checkout. Pass its assignment ID to code, architecture, document, annotation and catalog tools.

> **workflow_submit** — Submit the current task's named outputs at the position from the brief. Git captures the patch. Give a reason for each omitted optional output, or send only a blocker with assignment and position. Inspect the verdict and read the next brief before continuing.

> **workflow_consolidate** — As the claimed coordinator, inspect each group's outputs and diff, resolve conflicts and verify the combined result. Include a review for every group and a handoff for the next stage or the owner.

## 3. Result of `workflow_start`

Request sent: "The owner is inspecting the instructions this workflow gives to agents. No refactoring target has been chosen yet. Do not edit code."

The response listed 16 stages. Only stage 1 had assignments.

| # | Stage | Title | Status | Description |
|---|---|---|---|---|
| 1 | requirements | Confirm requirements | active | Agree on the behavior to preserve and the questions that still need answers. |
| 2 | blind | Design independently | queued | Two designers sketch the system from the same brief before seeing the existing code. |
| 3 | structure | Choose a design | queued | Compare how both designs handle adding and removing the same feature, then choose one. |
| 4 | contracts | Check the interfaces | queued | Ask new readers to predict what each function does from its name, inputs and outputs. |
| 5 | discovery | Trace current behavior | queued | Trace how the code works today and identify what could break if its parts move. |
| 6 | ownership | Review responsibilities | queued | Trace where each decision belongs and look for steps that could work on their own. |
| 7 | reuse | Find shared rules | queued | Look for repeated rules and check whether one version could handle every case. |
| 8 | readability | Check readability | queued | Check whether file and function names tell readers where to find each part and how to use it. |
| 9 | maintainability | Test simpler designs | queued | Compare how simpler designs handle difficult cases and how much work a new case would take. |
| 10 | correctness | Check for failures | queued | Rank likely failures by harm and find user outcomes that the tests never check. |
| 11 | assessment | Recommend improvements | queued | Explain which parts to separate or share and suggest a safe first change without editing code. |
| 12 | solution | Map the changes | queued | Show how the new structure preserves every result, error and side effect of the original code. |
| 13 | preparation | Plan the work | queued | Put tests, rule changes and code edits in order so existing features keep working. |
| 14 | approval | Get owner approval | queued | Ask the owner to approve the exact rules and package versions before making any edits. |
| 15 | implementation | Make the changes | queued | Reorganize the code, update the parts that use it and remove the pieces no longer needed. |
| 16 | verification | Verify the changes | queued | Repeat the original checks to catch changes in behavior and confirm the code follows the rules. |

Stage 1 assignments:

| Assignment | Name | Role | Context | Status | Task |
|---|---|---|---|---|---|
| `767189543940812` | brief | group | project | ready | `describe/requirements` |
| `4085332685122163` | coordinator | coordinator | report | waiting | `evaluate/consolidation` |

Coordinator objective: "Review the group's evidence against its objective. Record what passed, what changed and what should happen next."

## 4. Brief for assignment `767189543940812` (`workflow_brief`)

- **stage** `requirements`, **position** 1, **scope** `[]`, **worktree** `null`, **inputs** `{}`, **approval** `null`

> **instruction** — Inspect the baseline without changes. Submit the declared outputs. Other reviewers share this checkout.

> **objective** — Resolve material questions and pass only observable obligations to the designers.

### Task `describe/requirements` — "Confirm user requirements"

> **description** — Write the requirements for a blind design.

> **when** — A project or change needs a brief before blind design and concept work.

**instructions**

```
1. Use the supplied Goal or read it when project access permits. For a report-only
   assignment use the supplied evidence alone. Name the promise and who would notice
   if it failed. Ask only about gaps that change the outcome. Keep source and history
   closed through the blind design, concept model and contract review.
2. Identify who decides whether to proceed, who does the work and who verifies or recovers it. For each distinct decision, record what that person knows at the time. Describe each user's inputs, outcomes, side effects, failures, exclusions and unavoidable constraints in domain terms. Give examples on both sides of each boundary.
   Draft What, How and Why for each distinct outcome in the run. Keep open questions separate.
3. A removal note challenges a responsibility. Ask which outcome can disappear and what must survive. Keep its target and revision with the coordinator. Do not infer consent to retire behavior.
4. Ask about gaps or conflicts. For undocumented gaps, an isolated reader may extract only observable obligations. Block if material questions remain or isolation is unavailable.
5. Keep evidence with the coordinator. Give each designer the same sanitized brief separately. Exclude filenames, internal names, code, architecture, algorithms and proposed solutions.
```

**done**

```
- **Deliverable** One row per user decision in the blind brief. Supply sources and open questions separately for the coordinator.
- **Check** Each obligation has a concrete case and a source. The brief stands alone and all questions that could change the design are settled.
```

**example**

```
- **Input** `docs/cancellation.md` promises full refunds through 6 pm. A customer reports a $45 refund one minute later.
- **Action** Compare cancellation of a $45 ticket at the cutoff and a minute later. Keep the terms and receipt with the coordinator.
- **Result** The brief requires a $45 refund at 6 pm. The later refund is an observation only. Design waits for a decision on the grace period.
```

**outputs**

- `brief` (data) — "Give each person's decision and reason together. Show inputs in the examples. Keep sources and proposed solutions out."
  - `outcomes[]` (min 1): required `person`, `decision`, `result`, `examples[]` (min 1); optional `input`, `known[]`, `effects[]`, `failures[]`, `why`
  - optional `constraints[]`, `exclusions[]`
- `evidence` (data) — "Coordinator record of sources for each obligation and questions that could change the brief."
  - `obligations[]` (min 1): `outcome`, `sources[]` (min 1)
  - `questions[]`

No schema field carries a description.

### Skills attached (six, in order)

**process/guidance** — Find relevant project guidance before each task (preload, tag `general`)

```
# Which conventions apply to this task?

Start every task by reading the assigned skills. For a blind or report-only
assignment, use only the supplied brief and lessons. Keep project resources closed.

With project access, search the skill catalog before planning or editing.
Describe the outcome and a failure that would change the design. Narrow the
results by domain. Read each relevant match in full. Say which decision
it changes. Repeat for each new task or responsibility.

**Example.** For a worker saving an order, search for “save order and schedule
fulfillment together”. Browse the `database` tag and try `workers` with “lost reply”.
Read the transaction, queue and retry guidance before choosing a storage design.

Search uses local embeddings and text when the model is installed. If ranking is
text only, say so and try concrete words and tags. If nothing fits, use the Goal
and confirmed requirements.

Before writing guidance, compare related examples. Combine duplicate decisions
and keep a distinct example for each meaningful exception. Choose tags from the
fixed domains in `catalog_search`. For example, use `database` for row locking
and keep `SELECT FOR UPDATE` in the example. Each domain needs at least two skills.
```

**purpose/requirements** — Identify behavior that must survive a change (tags `requirements`, `refactoring`)

```
# What would break for a caller?

Name the person, triggering input, visible result and failure. Find the promise
in the approved Goal, a requirement or the owner’s decision. Write two cases
that must yield different answers.

**Example.** A search for a customer can return no match or two equally plausible
matches. The clerk can offer registration in the first case and must disambiguate
in the second. Replacing the search engine must preserve that distinction.

Keep paths, blame and suggested fixes out of a blind brief. During discovery,
check the current callers, tests and cited revision. If the code moved, find
the new owner. A test can preserve an accident. Resolve disagreements before
dropping behavior. Retiring a wrapper gives no authority to delete stored records.
```

**purpose/perspective** — Find the decision behind a request (tag `requirements`)

```
# Where does the person get stuck?

When someone says “make it simpler”, walk through the last difficult case.
Ask what they saw, what they expected and which choice they could not make.
Include the person who starts the work, whoever checks it and whoever must recover
if it fails. Ask for clarification only when different answers would change the design.

**Example.** A clerk sees a timeout after submitting an order. They need to
know whether to submit again. A shorter message alone leaves that decision
open. Showing the saved order or a way to check its status lets them proceed.

Give someone the same information without coaching. Can they choose the right
next action? Update the brief if the example reveals a missing requirement.
```

**representation/requirements** — Write one use case per independent outcome (tags `requirements`, `documentation`)

```
# Can the reader find the right requirement?

Use the `use-case` template. Give each independently changeable outcome a stable
ID and a title in the user’s words. Reuse an existing ID when the outcome stays
the same. Tell the story in the order the user experiences it.

**Example.** For `bakery/reserve`, use the title “Reserve the last loaf”.

- **What** A customer can reserve a loaf for pickup.
- **How** The first confirmed request reserves the last loaf. Later callers
  learn that it is taken.
- **Why** The bakery promises reliable pickups. Double booking leaves someone
  empty-handed.

Check that the title and first sentence identify the outcome. Link the deciding
rule if a reader needs further detail. Keep storage and implementation choices
in their own documents. A change to order storage should leave this promise intact.
```

**process/blind** — Design from requirements without seeing the implementation (tags `architecture`, `requirements`)

```
# What may a designer see?

Prepare a short brief for one concrete package. State who uses it, what they
can do, observable outcomes, limits and failure cases. Include only binding
constraints and the general principles needed to reason about them.

Keep source, current names and paths, saved graphs, flow definitions, findings,
implementation advice and competing plans outside the brief. Use fresh contexts.
Have the coordinator resolve missing requirements without revealing a solution.

**Example.** Give the designer “A group gets all requested seats or none. If A8
is taken, A7 must remain free.” Withhold the current database layout, a proposed
reservation class and the patch that exposed the bug.

**Check.** Each statement should describe required behavior or a genuine constraint.
If a designer saw an implementation or another proposal, start again in a clean
context. A changed requirement needs a fresh brief. A failed check under unchanged
requirements calls for correcting the design and repeating the check.
```

**process/independence** — Produce independent designs before comparing them (tag `architecture`)

```
# What must each independent proposal contain?

Give each fresh designer the same short behavioral brief. Work separately without
the implementation. Save each proposed design before sharing any alternative.

1. Name the domains and each decision they own. Describe values, entities,
   collections and stateless operations in familiar words. For each, say how
   it is built, what it holds, what it guarantees and how it relates to the others.
2. Sketch the parts of each object. Separately order dependencies from simplest
   to most dependent. Resolve cycles. Propose one main concept per file and the
   public signatures a caller would need.
3. Trace one success, one refusal and adding or removing a variant. Show who
   decides, what changes and how a loop ends. Keep the proposal at design level.

**Example.** In `path`, `Path.parse(text)` constructs a valid path and `join(name)`
returns a new path without touching disk. In `directory`, `Directory.ensure(path)`
creates a missing directory and succeeds if it already exists.

Read the signatures as a caller. If you cannot predict inputs, results and effects,
reconsider the name or owner. Compare sealed proposals against the same cases.
```

## 5. Brief for the coordinator `4085332685122163`

```
{"kind":"failed_precondition","message":"assignment is not available"}
```

## 6. Workflow definition (`catalog_read`), groups and tasks per stage

| Stage | Group (context) | Tasks |
|---|---|---|
| requirements | brief (project) | describe/requirements |
| blind | independent (blind) | design/independent |
| blind | primary (blind) | design/domains, design/concepts, design/responsibilities, design/architecture |
| structure | selection (report) | evaluate/alternatives, design/solution |
| contracts | outline (report) | design/interfaces, evaluate/outline |
| discovery | baseline (project) | describe/scope, describe/constraints, describe/dependencies, describe/behavior, describe/alternatives |
| ownership | architecture, concepts, exposure (project) | evaluate/architecture; evaluate/concepts; evaluate/exposure |
| reuse | abstraction, generality, duplication (project) | evaluate/abstraction; evaluate/generality; evaluate/duplication |
| readability | interfaces, naming, paths (project) | evaluate/interfaces; evaluate/naming; evaluate/paths |
| maintainability | necessity, complexity, patterns (project) | evaluate/necessity; evaluate/complexity; evaluate/patterns |
| correctness | reliability, tests, glance (project) | evaluate/reliability; evaluate/tests; evaluate/glance |
| assessment | recommendations (project) | design/dependencies, design/extraction, design/ports, evaluate/report |
| solution | preservation (project) | design/decomposition, design/behavior |
| preparation | plan (project) | design/tests, design/migration, design/specification, design/changes |
| approval (when policy_changed) | consent (report) | design/approval |
| implementation | increment (project) | change/specification, change/tests, change/implementation, change/integration, change/removal, change/documentation |
| verification | acceptance (project) | evaluate/behavior, evaluate/interfaces, evaluate/compliance, evaluate/boundaries, evaluate/report |
