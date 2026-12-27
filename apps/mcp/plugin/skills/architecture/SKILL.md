---
name: architecture
description: Works with arch.spec, the file that says which layers a repository has, what each may use, and what its code and files look like; `linter` holds the repository to it. Use it before adding or moving files where there is an arch.spec, when `linter check` finds something, and when someone wants an architecture, layers, boundaries or conventions set up, written down, enforced or changed.
---

The plugin CLI is `../../bin/linter`. Examples below use MCP unless prefixed with `linter`.

## Workflows

For a new installation run `linter init` followed by `linter seed` in the project directory.
Then start `start_new` for an empty project or `start_existing` for existing code.

Resume with `workflow_status`. For new work, list workflows with `catalog_read(kind="workflow")`
and call `workflow_start(name, request)`. Use `design` for features and fixes, `refactor` for structural
changes or `refactor` with `mode=review` for assessment only. Use `mode=plan` for a proposal.

Follow the current task and its lessons. Delegate when required. Use `workflow_mark` at the current
position with evidence for completion, a skip reason or a blocker. Only `change/` tasks edit files.

## Project documents

Use `docs_templates_read()` for templates and `docs_read()` for documents and package manifests. Read the goal with
`docs_read(id="goal")` when present. Use `docs_read(path="src/pay.ts")` for direct and package
links or `docs_read(package="package.json")` for a manifest. Read relevant documents by ID.

After edits, check `docs_read(stale=true)` across the repository. Inspect each document's
`changed` paths. In an authorized change task, correct the text and links with `docs_save`.
Send the ID, template, full body, files, any package and the current revision for updates.
On conflict, reread and reconcile. A note links one file only. Other documents can stand
alone or track individual files, one package, or both.
It tracks Git-visible additions, edits and deletions outside nested packages and ignored paths.

Recheck `docs_read(stale=true)` before finishing. Any remaining result blocks a full run.
Report out-of-scope blockers. Keep plans and reviews read-only.

## Writing code

1. With a spec, use `arch_overview()` for layers and `arch_overview(path="src/pay.ts")` before adding or moving a file.
2. Use `code_search(query="payment retry")` for existing code and `code_outline(targets=["src"])` for declarations.
3. Copy `files[].items[].target` into `code_expand(targets=["src/pay.ts:42"])` for source and dependencies,
   then `code_impact(targets=["src/pay.ts:42"])` for consumers and tests. Verify `possible` matches.
   Pass `next` as `offset` to continue.
4. Run the relevant tests and `arch_check(paths=["src/pay.ts"])` for changed files.

Do not loosen `arch.spec`, add an `except` or run `linter accept` to make a finding go away:
that is for the person to ask for. Where a finding is wrong for one place, say why there, in a
comment above it: `linter:allow <rule> -- <why>`.

## Setting it up

A perfect architecture is where things can be added and removed, and nothing has to be modified. The spec defines
that: where things go, how they have to be, and from where they may be used. A line the next feature or the next
library would have to edit is a list of what is there today, and does not belong in it.

1. Only when setup is requested, start `start_new` for an empty project or `start_existing` for existing code.
   Interview the person and consult `linter describe arch.spec` for syntax.
2. At `design/specification`, record the exact proposed `arch/arch.spec` as the completion note without fences.
3. At `design/approval`, show the proposal and goal, then stop. Only the person may approve in the UI or
   with `linter workflow approve RUN POSITION`. Never approve or accept findings on their behalf.
4. Resume with `workflow_status`. At `change/goal`, save the approved goal with `docs_save` using
   ID and template `goal`. Link existing files only. Setup permits an empty file list.
   Verify `docs_read(id="goal")` returns `stale=false` before marking done.
5. At `change/specification`, call `workflow_apply` with the run number alone.
   Verify the lock and coverage with `linter gaps`, `arch_overview()` and `arch_check()` before marking done.

## Adding a rule

Use `arch_dependencies()` to compare observed dependency arrows with layer order and permissions.
Pass `path="src/pay.ts"` to trace callers and dependencies. Fix the reported edge, rerun the
same query, then run `arch_check()`. Keep the agreed layer order unless a policy change is approved.

List rules with `arch_rules()` and inspect syntax with `arch_rules(names=["nesting"])`. For an authorized
policy change, use `linter add nesting`, edit the relevant layer, then run `linter lock` and `arch_check()`.

Where none fits, one can be written: https://github.com/opentyped/linter#a-rule-of-your-own

## Also

- `linter search init` gets a model of 64 MB, once: then code is found by what a question means too, and not only by its words.
- In CI: `- uses: opentyped/linter@v0.2.0`, or `linter check`, which ends with 1 when it finds something.
- `linter check <path>…` tells only of those files; `--json` gives everything as JSON.
