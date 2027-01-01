---
template: process
directory: domain/workflows
dependencies:
  files:
  - domain/workflows/crates/toolbox/src/search.rs
  - domain/workflows/crates/workflow/src/builtin.rs
  - domain/workflows/crates/workflow/src/catalog.rs
  - domain/workflows/crates/workflow/src/definition.rs
  - domain/workflows/crates/workflow/src/library.rs
  - domain/workflows/crates/workflow/src/run.rs
reviewed:
  domain/workflows/crates/toolbox/src/search.rs: c0b07412e0182d7a
  domain/workflows/crates/workflow/src/builtin.rs: e88355f366dc2fca
  domain/workflows/crates/workflow/src/catalog.rs: 0a74af440da751c4
  domain/workflows/crates/workflow/src/definition.rs: b76250f4c4dc37ad
  domain/workflows/crates/workflow/src/library.rs: 91b5f85a5902e299
  domain/workflows/crates/workflow/src/run.rs: d5cb25406061e8b8
workflow_id: 121
---
# Verify a workflow change

## Steps

1. Start a test run. Record the stage ID, title and description and one task’s instructions, skills and output contract.
2. Override a built-in task with its complete definition. The path supplies the ID. For `describe/requirements` use `.stopslop/tasks/describe/requirements.yml` and omit `id` inside the file. Change the title. Find it by its new title, preview the workflow and start a second run.
3. Give a project skill the tags `[database, workers]`. Find it by tag, then search within that tag by intent. Open the full definition.
4. Compare the two assignments. Submit one invalid result and one valid result. Remove the override and inspect a new preview.

## Checks

- Every built-in skill has a title, description and at least one domain. Older project skills can omit these fields and use the first line as a summary. Try a title containing only spaces. The error should name `title` and leave the saved skill intact.
- An exact tag ignores case and lists every match. Adding a query ranks only matching skills. A query alone searches across domains. Check both local embeddings and text search. In a test project, try saving `[database, row-locks]` or `[database, database]`. Both fail and leave the prior definition intact. Removing a tag must leave at least two skills in its domain.
- Open a copied task naming `process/refactoring` and `process/testing`. Without a project definition of the old skill, expect one `process/testing` link at the first position. Likewise, `structure/removal` resolves to `structure/extension`, and `purpose/business` to `purpose/goal`. Existing project definitions take priority. Reading leaves the file and earlier runs unchanged. Use current IDs on new submissions.
- The first run keeps the original stage heading and task instructions. Only new runs see edits. Removing the override restores the built-in. A project-only ID disappears when removed.
- Set `preload: true` on a skill. Reconnect in the project and check that the new instructions include that skill. A new project brief includes it once, even when the task names it too. The first run keeps the skills it started with. Blind and report groups receive only the skills their tasks name.
- A missing skill or invalid contract leaves the previous definition intact.
- Rejected submissions leave the task pending. The coordinator sees accepted outputs and reasons for optional omissions.
