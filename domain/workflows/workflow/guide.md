# Engineering work

A workflow orders tasks for one user intention. A task gives one agent one result to
deliver. A skill teaches a decision that recurs across assignments. References go
from workflow to task to skill. A step is just a heading for tasks.

## Where a skill belongs

Complete the sentence “After reading this I can decide ___.” Classify that decision.
An example, a reason or a consequence may cross several subjects. Keep them with the
decision they explain. Split two lessons when each can change independently and each
would help a different assignment. Give a shared principle one home.

For a single claim use its assertion as the lesson. Apply these tests in order.
The first match owns it. If two independent assertions pass different tests, split
them and classify each again.

1. **process** — The decision concerns how people or agents work. This includes
   selection of software, gathering evidence, tests as evidence, review, deployment
   practice and runbooks. A program executing an operation is a product even when
   it happens to be a developer tool.
2. **purpose** — The lesson sets a requirement, permission or constraint on the
   product or its users. Who owes what to whom? Include caller obligations and
   required guarantees. An observed outcome alone cannot establish an obligation.
3. **representation** — The decision concerns how a meaning is expressed or
   encoded. Change the notation, name, layout, units, data encoding or rendering
   while keeping the intended meaning. This includes mismatches between expressions.
4. **structure** — The decision assigns identity, responsibility, ownership,
   containment or dependency. Which parts exist, what do they offer and who knows
   whom? Includes static call paths, shared resources and module boundaries.
5. **behavior** — The decision concerns execution. What happens under a particular
   input, state, ordering or failure? Include costs, timing, possible outcomes and
   what a running implementation enforces.

Do not infer a requirement from a word like “requires”. A gateway rejecting an
upload is behavior. A client obliged to supply a checksum is purpose. A schema
spelling that checksum in hex is representation. A component owning validation is
structure. Choosing a library to validate it is process.

API design teaches how to divide a capability into public operations, so it lives
in structure/api. Keep a worked HTTP example there. A separate lesson on spelling
URLs belongs in representation. Selecting open source software lives in
process/selection even when the example involves databases. For an unclear topic
such as “timeouts”, ask for the decision before assigning it. If no test matches,
flag the gap in this guide. Never create a catch-all.

## Writing a skill

Use `skills/<category>/<subject>.md`. Put the decision in the heading. Start with
the first useful distinction. Skip the introduction.

- Assume an experienced developer. Keep a rule if it settles a plausible choice,
  identifies an easily missed failure or specifies a project convention.
- Replace generic advice with the condition that changes the decision. For example,
  “If swapping byte and character offsets compiles, give them distinct types.”
- Read the skill without its task. Cut repeated instructions and anything the
  reader could infer from the heading alone.

## Where a task belongs

Finish “The caller gets ___.” Ignore the tools used along the way. Split separately
requested results, even if they share a category. A test run used only as evidence for
a verdict is internal to that verdict.

1. **change** — A persistent modification is required. Editing code, tests, CI,
   documentation or approved project decisions qualifies. Temporary measurements
   and answers passed between agents do not.
2. **design** — The answer selects or proposes a future state, policy, name, plan
   or example. A choice between alternatives is design.
3. **evaluate** — The answer judges an existing or proposed thing against a
   criterion, including fitness, risk, safety, correctness or regression. Comparing
   alternatives against criteria is evaluation.
4. **describe** — The answer establishes observations, explanations, measurements or
   existing obligations. A yes/no question about what happens is still description.
   “Does it retry?” describes. “Does it meet the retry budget?” evaluates.

A proposed patch is design. Applying it is change. Measuring latency is describe.
Checking a latency target is evaluate. “Fix it and prove it” has two results.
Resolve unclear persistence or criteria from the request before assigning work.

## Choosing a workflow

Initialize the project with `linter init`, then install defaults with `linter seed`.
Reseeding replaces bundled skills and tasks by ID. Keep local variants under distinct IDs.
Start the setup workflow before writing rules. Only apply the approved proposal.

Choose by the requested outcome. Split independent intentions and run prerequisites
first. An existing spec by itself neither requests setup nor proves it complete.

| Intention | Entry point |
| --- | --- |
| Establish architecture where there is no project source | start_new |
| Establish architecture around existing project source | start_existing |
| Change observable behavior, including fixing a bug | design |
| Preserve behavior while improving or assessing existing work | refactor |

A new latency guarantee changes the contract. Making an implementation faster within
the same contract preserves it. A feature in an empty repository can follow setup.
A missing spec during an unrelated fix is a constraint to report. Only set one up
when requested. For a single question or assignment, use the relevant task directly.

## Running a workflow

Use `catalog_read(kind="workflow")` to list workflows or `catalog_read(kind="task", id="describe/scope")`
to read a definition. `catalog_save(item)` writes a complete definition for future runs.
MCP offers no deletion. `workflow_start` takes a name, request and optional
mode. Use `workflow_status` to resume a frozen run by number or omit it for the latest.
Use `workflow_mark` only at the current one-based position. Claim with `active`, record
evidence with `done`, give a reason for `skipped` or name the blocker with `blocked`.

Setup requires the interview, specification proposal and application in a full run.
Record the exact proposed `arch/arch.spec` as the `design/specification`
completion note without fences. At `design/approval`, show the proposal and goal, then
stop. Only a person may approve in the UI or with `linter workflow approve RUN POSITION`.
Agents cannot skip or complete this gate. Resume with `workflow_status`. At
`change/specification`, call `workflow_apply` with the run number alone. Verify the
lock and coverage before marking done.

## Project documents

Use `docs_read()` for summaries and package manifests. Read template requirements
with `docs_templates_read(id="process")` or omit the ID to list every template.
Read the current goal with `docs_read(id="goal")` if present. For each affected path,
use `docs_read(path="…")` to find explicit links and package coverage. Use
`docs_read(package="…")` for documents linked to a specific manifest. Read relevant
documents individually by ID before relying on their contents. Verify stale claims
against the changed sources.

Keep a proposed goal in the run through approval. At `change/goal`, save the agreed
Markdown with `docs_save` using `goal` for both ID and template. Link only existing
files. An empty project can start with `files=[]`. Verify the saved goal is current
before marking the task done.

Only change tasks may save documents. Follow the returned template and supply the
complete body and associations. A note tracks one file and no package. Goals, objectives
and processes can stand alone. To require review when code changes, link
explicit files with one manifest from `packages`. Package membership follows Git-visible
files, excluding ignored files and nested packages. Additions and deletions count.

After edits and before finishing, run `docs_read(stale=true)` across the repository.
For each result, read the full document, inspect its `changed` paths and correct the
explanation and links in an authorized change task. Pass that read's `revision` to
`docs_save`. It covers the document and observed source contents. On conflict, reread
and review the differences. Whitespace changes alone cannot renew a review.

Repeat the unfiltered stale check. A full run cannot finish while any document is
stale, even by skipping the last task. Report out-of-scope documents and their paths
as blockers. In plans and reviews, report proposed corrections without saving.

## Files and execution

A task's id is its path below tasks/ without .yml. Use five fields. The description
names the result. The when field says where it applies. Skills lists subject paths
relative to skills/ without .md. The goal gives the work and its limits. Done states
what evidence a second reader can check. No field repeats the category or id.

Each top-level .yml file names a workflow by filename. It has a description and
ordered steps. Each step maps one local heading to a list of task ids. A heading
adds no instruction. Record results in list order, even for independent
assessments of the same snapshot.

The user's agent coordinates the run. Pass the request, permitted scope, relevant
earlier results and listed skills to each assignment. Keep the results in the run.
For design/independent start a fresh agent with only its allowed inputs. If that
is impossible, report the missing independent check. Never claim independence
for a second reading by the same agent.

For each task, check when against the request and evidence. Skip inapplicable work
with a reason. Check done against the current subject and revision. Reuse an
existing result only with evidence. Otherwise do the work and check done again.
A failed check identifies the earliest result to correct. Repeat dependent work
after a correction. Stop and report the gap if required evidence is unavailable
or a retry cannot progress. A verdict can be complete and negative.

Use process/asking for a material unknown. With questions disabled, label reversible
assumptions and stop only work that needs an unresolved commitment. An assumption
never proves consent. Keep approvals tied to the exact proposal.

In a review, run refactor through assessment. The final design tasks in assessment
supply read-only recommendations for the findings. Stop after the report. For a plan, keep proposed artifacts
in the run, omit changes and checks requiring applied work, then summarize proposed
changes, tests and risks. Setup plans include the proposed goal and spec. On a
full run repeat the implementation step for each planned increment, checking the
build, relevant behavior and architecture before advancing. Verify the whole
result at the end. Report pre-existing failures separately. A broken baseline
does not authorize accepting findings or weakening rules.

Only change tasks edit project files. Use the approved scope and preserve unrelated
work. Setup can finish with disclosed existing violations if the spec is active
and coverage gaps are resolved. A code change requires passing relevant checks
and no new violations. Distinguish blocked checks from passing checks.


## Close calls

- A permission granted to a caller is purpose. A postcondition observed after an
  operation, including rollback, is behavior. A statement about what a component
  *may* do because of a rule differs from what *can* happen at runtime.
- The arrangement of words or fields on a form is representation even for a
  form used during development. A rule for reviewers filling it in is process.
- Grouping artifacts into containers is structure, whether the containers are
  processes, directories, database tables or binary sections. Expressing a value
  inside a container is representation. A possible outcome when it fills is
  behavior. Split deployment location from overflow behavior.
- Partition by independent decisions. Two examples of the same lesson can stay
  together. A correction and a separately requested regression test each need
  evidence of completion even though both change the project.


## Review coverage and independence

For each applicable review, enumerate the items in scope before judging them.
Keep the inventory and findings in the run, grouped by task and location. A finding
names the evidence, consequence and remedy. Report examined, omitted and uncertain
items even when no defects turn up. Recheck superseded findings after a revision.

Give a fresh reader only the material named in a prediction exercise, without
tools or inherited context. Record the prediction before revealing the answer.
Keep the independent design separate from the primary designers until comparison.
If a required reading cannot run, disclose the gap and leave that check incomplete.
An assessment can report a failed reading. During implementation correct the
contract or composition and repeat with a fresh reader. Stop if blocked.

## Endpoint and frontend ownership

Keep each endpoint in its own module with its request, validation, handler, response
and encoding. Keep each frontend feature’s API calls, state, components and styles
together. Pages compose features. Extract shared controls or transport code when a
second consumer needs them. Keep business rules in the domain. Check that removing
one endpoint or feature leaves unrelated modules and shared resources intact.

## Applying the rules

Use process/review for index queries and process/compliance for arch.spec.
Apply language advice only to the relevant language. In design/responsibilities
use structure/ownership for persistent data and structure/components for UI work. An assignment can draw on a listed skill without
performing a separate review of that subject.

Stop a setup plan after architecture and a development plan after preparation.
Use evaluate/report at either stop. In a refactor plan the assessment report is
intermediate. If there is no supported change to make, report that and stop.
For a focused review assess only requested concerns and dependencies that affect
them. A general review includes every assessment concern. An empty inventory is evidence
that a concern does not apply. For focused work include the required discovery first.
Review dependency paths before proposing their corrections, reusable work and duplicates
before extraction, and outside access and tests before port proposals. Use current-run
notes signed by task and location. Reuse relevant existing notes only after rechecking
them. Persist notes across runs only on explicit request.

A repeated task checks its new inputs. The second setup goal reconciles architecture
decisions before writing. A proposed move or contract from assessment must be revisited
if the selected model changes. Never reuse a reader verdict across a changed part,
composition, contract or consumer, even if the public signature stayed the same.

For each implementation increment, verify changed parts and compositions with fresh
readers, then check behavior and compliance before advancing. Never present an incomplete
independent check as a successful review. When version-control changes are requested,
keep each verified structural increment separate from any approved behavior fix.

A setup plan includes the applicable checks in process/compliance. Without an existing
project, derive entity candidates only from stated requirements. With no justified entity
yet, record that and use general constraints. Recheck the proposed design against existing
code during setup without moving it. Report which parts would have to move and the
examples that must survive. Existing violations remain visible. Enforcement, cleanliness
and implementation progress have distinct verdicts.

Only setup or explicit policy work can apply a proposed rule change. Otherwise report
the proposed delta and any missing verification. A local change does not require setting
up a missing spec. A skipped policy edit never implies approval.

For example, a parser bug with a known failing input needs its scope, contract,
constraints and baseline. A regression case and the correction can be one
increment. Skip independent design when no boundary or responsibility model
changes unless the user requests it. Replacing the whole parser package requires an independent proposal,
comparison and verification on the same inputs. A request to review that package
ends with findings, even when they suggest an obvious fix.
