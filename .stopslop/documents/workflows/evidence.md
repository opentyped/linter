---
template: use-case
directory: domain/workflows
dependencies:
  files:
  - domain/workflows/crates/workflow/src/submission.rs
  - domain/workflows/crates/workflow/src/verify.rs
  - domain/workflows/crates/workflow/src/verify/graph.rs
reviewed:
  domain/workflows/crates/workflow/src/submission.rs: 9d7e1215b9a23b3e
  domain/workflows/crates/workflow/src/verify.rs: be56b5d744b7174b
  domain/workflows/crates/workflow/src/verify/graph.rs: 278fa1583b58bcf9
---
# Require evidence before advancing

## What

A reviewer can tell what the agent delivered and why the task advanced or stopped.

## How

Stopslop checks outputs and scoped paths, then confirms the task position. A repeated path fails. Record rejections with a reason and no outputs. Retry at the same position. Before read-only work, recheck the last writer’s work and required changes. The next reader can inspect those edits. One group advances after its final check. The main agent reviews parallel contributions together.

Check the graph and ontology chosen in planning. Verify the starting revision and overview order against the last published edit. Replay every related flow. Return the task for correction if a case is missing or its outcome differs.

## Why

A valid submission can still answer the wrong question. The reviewer compares the result with the Goal.