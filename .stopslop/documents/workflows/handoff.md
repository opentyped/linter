---
template: use-case
directory: domain/workflows
dependencies:
  files:
  - domain/workflows/crates/workflow/src/consolidation.rs
  - domain/workflows/crates/workflow/src/inputs.rs
  - domain/workflows/crates/workflow/src/integration.rs
reviewed:
  domain/workflows/crates/workflow/src/consolidation.rs: 6af130eccf5d74e8
  domain/workflows/crates/workflow/src/inputs.rs: c23dc4b49616957c
  domain/workflows/crates/workflow/src/integration.rs: 2ed5e5c5a8cedadc
---
# Carry work between stages

## What

An agent can use the last result and look up earlier decisions.

## How

One agent runs each group’s tasks in order. One group advances after its final verified task without a separate lead review. If a reader finishes the group, the last writer must already have passed the combined checks. Parallel groups start from the same snapshot. The main agent selects one proposal or reviews the combined changes. Resolve conflicts only in participating files.

C gets references to B’s published results and earlier work in C’s group. For a price rule from A, search `workflow_inputs` by name and read the ID with `workflow_output`. Markdown arrives as written. Selection and access limits still apply.

## Why

Designers can disagree without overwriting each other. The owner can inspect each stage diff before deciding whether to apply the final change.