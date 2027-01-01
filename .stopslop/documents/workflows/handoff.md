---
template: use-case
directory: domain/workflows
dependencies:
  files:
  - domain/workflows/crates/workflow/src/consolidation.rs
  - domain/workflows/crates/workflow/src/integration.rs
reviewed:
  domain/workflows/crates/workflow/src/consolidation.rs: 294de77ba18552f3
  domain/workflows/crates/workflow/src/integration.rs: 8fae5b80bcff90f1
---
# Carry work between stages

## What

An agent can use the last result and look up earlier decisions.

## How

One agent runs each group’s tasks in order. One group advances after its final verified task without a separate lead review. If a reader finishes the group, the last writer must already have passed the combined checks. Parallel groups start from the same snapshot. The main agent selects one proposal or reviews the combined changes. Resolve conflicts only in participating files.

If C follows B, its brief lists results B published and earlier work in C’s group. For a price rule from A, search `workflow_inputs` by name and read the ID with `workflow_output`. Publication, selection and blind access still apply.

## Why

Designers can disagree without overwriting each other. The owner can inspect each stage diff before deciding whether to apply the final change.