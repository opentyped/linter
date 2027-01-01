---
template: process
directory: domain/workflows
dependencies:
  files:
  - apps/stopslop/src/api/routes/catalog.rs
  - domain/workflows/crates/toolbox/src/search.rs
  - domain/workflows/crates/workflow/src/catalog.rs
  - domain/workflows/crates/workflow/src/definition.rs
  - domain/workflows/crates/workflow/src/embedded.rs
  - domain/workflows/crates/workflow/src/library.rs
  - domain/workflows/crates/workflow/src/run/frozen.rs
  - domain/workflows/crates/workflow/src/stage.rs
  - domain/workflows/crates/workflow/src/workflow.rs
  - domain/workflows/workflow/aliases.yml
reviewed:
  apps/stopslop/src/api/routes/catalog.rs: cc330ac7d7159086
  domain/workflows/crates/toolbox/src/search.rs: c0b07412e0182d7a
  domain/workflows/crates/workflow/src/catalog.rs: 719ab653997f032d
  domain/workflows/crates/workflow/src/definition.rs: fb98384149209874
  domain/workflows/crates/workflow/src/embedded.rs: 0abab314d88b117b
  domain/workflows/crates/workflow/src/library.rs: 29b0ac983922b55f
  domain/workflows/crates/workflow/src/run/frozen.rs: 7a4f10b98ac74b5f
  domain/workflows/crates/workflow/src/stage.rs: ec53eeb695149558
  domain/workflows/crates/workflow/src/workflow.rs: 7d8fe038e9b902ba
  domain/workflows/workflow/aliases.yml: 4c800a7f2acc7a43
workflow_id: 121
---
# Verify a workflow change

## Steps

The release embeds `domain/workflows/workflow/`. A file under `skills/`, `tasks/` or `workflows/` supplies its ID from its relative path. For example, `tasks/custom/scan.yml` defines `custom/scan`. Add the file and rebuild. Ordinary entries need no registration. `aliases.yml` maps retired skills for copied tasks.

Only the release can attach `execution` settings. They identify operations such as owner consent, automatic lead review and setup, and select which parts of a bundled sequence an override must keep. The runner reads the actual stages and groups from YAML. The editor reads the corresponding IDs from `GET /api/catalog`. Omit `execution` from project files.

1. Start a test run. Record the stage ID, title and description and one task’s instructions, skills and output contract.
2. Override a built-in task with its complete definition. The path supplies the ID. For `describe/requirements` use `.stopslop/tasks/describe/requirements.yml` and omit `id` inside the file. Change the title. Find it by its new title, preview the workflow and start a second run.
3. Give a project skill the tags `[database, workers]`. Find it by tag, then search within that tag by intent. Open the full definition.
4. Compare the two assignments. The first run should keep its original task and preloaded lessons. The second should use the new title. Submit one invalid result and one valid result. Remove the override and inspect a new preview. Also try removing a required review from a copy of the bundled refactoring workflow. The preview should reject that change.

## Checks

- In a disposable build, rename the lead review task file. Verify the last assignment of a parallel preview and the editor link both use its new ID. Add `execution: [consent]` to a project task. The loader must reject it.

- Every built-in skill has a title, description and at least one domain. Older project skills can omit these fields and use the first line as a summary. Try a title containing only spaces. The error should name `title` and leave the saved skill intact.
- An exact tag ignores case and lists every match. Adding a query ranks only matching skills. A query alone searches across domains. Check both local embeddings and text search. In a test project, try saving `[database, row-locks]` or `[database, database]`. Both fail and leave the prior definition intact. Removing a tag must leave at least two skills in its domain.
- Open a copied task naming `process/refactoring` and `process/testing`. Without a project definition of the old skill, expect one `process/testing` link at the first position. Likewise, `structure/removal` resolves to `structure/extension`, and `purpose/business` to `purpose/goal`. Existing project definitions take priority. Reading leaves the file and earlier runs unchanged. Use current IDs on new submissions.
- A saved run keeps its original stage headings, task instructions and review steps. New runs see the updated definitions. Removing an override restores the built-in. A project-only ID disappears when removed.
- Set `preload: true` on a project skill. In a new project assignment check that it appears once, even when the task names it too. Existing runs keep their original lessons. Blind and report groups receive only the skills their tasks name.
- A missing skill or invalid contract leaves the previous definition intact.
- A rejection leaves the task pending. Try a read-only task followed by an edit. Check that the same agent gains write access only after the first task passes. One group finishes its stage directly. For parallel groups, the main agent reviews the accepted outputs and reasons for optional omissions.
