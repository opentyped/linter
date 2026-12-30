---
template: use-case
directory: domain/workflows
dependencies:
  files:
  - domain/workflows/crates/workflow/src/consolidation.rs
  - domain/workflows/crates/workflow/src/integration.rs
reviewed:
  domain/workflows/crates/workflow/src/consolidation.rs: 294de77ba18552f3
  domain/workflows/crates/workflow/src/integration.rs: f2dfc281247475fe
---
# Carry work between stages

## What

The next agent can start from one reviewed result even when several agents worked in parallel.

## How

Each group starts from the same snapshot. The coordinator reviews the contributions. With Compare the coordinator selects one alternative. With Combine the coordinator integrates the contributions. An unresolved conflict pauses integration. After a successful choice or integration, the coordinator prepares the handoff. The next stage receives the resulting snapshot and shared outputs.

## Why

Designers can disagree without overwriting each other. The owner can inspect each stage diff before deciding whether to apply the final change.