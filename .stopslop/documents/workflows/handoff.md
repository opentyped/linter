---
template: use-case
directory: domain/workflows
dependencies:
  files:
  - domain/workflows/crates/workflow/src/consolidation.rs
  - domain/workflows/crates/workflow/src/integration.rs
reviewed:
  domain/workflows/crates/workflow/src/consolidation.rs: 294de77ba18552f3
  domain/workflows/crates/workflow/src/integration.rs: df94007bbf5375ca
---
# Carry work between stages

## What

The next agent can start from one reviewed result even when several agents worked in parallel.

## How

Each group starts from the same snapshot. The coordinator reviews the contributions. With Compare the coordinator selects one alternative. With Combine the coordinator integrates the contributions. An unresolved conflict pauses integration. Stopslop checks that the coordinator changed only files from the participating groups. The coordinator summarizes the decision and the next step. The next stage receives the resulting snapshot and shared outputs.

## Why

Designers can disagree without overwriting each other. The owner can inspect each stage diff before deciding whether to apply the final change.