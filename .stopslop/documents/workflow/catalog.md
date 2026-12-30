---
template: process
directory: domain/workflows
dependencies:
  files:
  - domain/workflows/crates/workflow/src/catalog.rs
  - domain/workflows/crates/workflow/src/definition.rs
  - domain/workflows/crates/workflow/src/library.rs
  - domain/workflows/crates/workflow/src/run.rs
reviewed:
  domain/workflows/crates/workflow/src/catalog.rs: e35c8611cccc82cc
  domain/workflows/crates/workflow/src/definition.rs: c7879b223af9cc1a
  domain/workflows/crates/workflow/src/library.rs: 6368ef37886451a1
  domain/workflows/crates/workflow/src/run.rs: d5cb25406061e8b8
workflow_id: 121
---
# Verify a workflow change

## Steps

1. Start a test run. Record the stage ID, title and description and one task’s instructions, skills and output contract.
2. Override a built-in task with its complete definition. The path supplies the ID. For `describe/requirements` use `.stopslop/tasks/describe/requirements.yml` and omit `id` inside the file. Change the title. Find it by its new title, preview the workflow and start a second run.
3. Compare the two assignments. Submit one invalid result and one valid result. Remove the override and inspect a new preview.

## Checks

- The first run keeps the original stage heading and task instructions. Only new runs see edits. Removing the override restores the built-in. A project-only ID disappears when removed.
- Set `preload: true` on a skill. Reconnect in the project and check that the new instructions include that skill. A new project brief includes it once, even when the task names it too. The first run keeps the skills it started with. Blind and report groups receive only the skills their tasks name.
- A missing skill or invalid contract leaves the previous definition intact.
- Rejected submissions leave the task pending. The coordinator sees accepted outputs and reasons for optional omissions.
