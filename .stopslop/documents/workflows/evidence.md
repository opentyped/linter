---
template: use-case
directory: domain/workflows
dependencies:
  files:
  - domain/workflows/crates/workflow/src/submission.rs
  - domain/workflows/crates/workflow/src/verify.rs
  - domain/workflows/crates/workflow/src/verify/checks.rs
  - domain/workflows/crates/workflow/src/verify/delivery.rs
  - domain/workflows/crates/workflow/src/verify/graph.rs
reviewed:
  domain/workflows/crates/workflow/src/submission.rs: 205e2aa49bb96387
  domain/workflows/crates/workflow/src/verify.rs: 51b5279e63378bd8
  domain/workflows/crates/workflow/src/verify/checks.rs: 7482f67f700a8f32
  domain/workflows/crates/workflow/src/verify/delivery.rs: d3cb2ccdf0578223
  domain/workflows/crates/workflow/src/verify/graph.rs: d4dc90c3d1bc92c1
---
# Require evidence before advancing

## What

A reviewer can tell what the agent delivered and why the task advanced or stopped.

## How

Submit a short Markdown answer for a text output. For compliance, name the checks and explain gaps. Stopslop runs the architecture check and records baseline findings and skipped rules. Saying “passed” cannot clear a new violation.

Stopslop checks the outputs, paths and task position. A repeated path fails. Reject with a reason and no outputs. Retry at the same position. Before read-only work, recheck the last writer’s changes.

For graph edits, verify the chosen graph, ontology, starting revision and overview order. Replay every related flow. Return missing or incorrect outcomes for correction.

## Why

A valid submission can still answer the wrong question. The reviewer compares the result with the Goal.