---
template: use-case
directory: domain/workflows
dependencies:
  files:
  - domain/workflows/crates/workflow/src/claim.rs
  - domain/workflows/crates/workflow/src/consolidation.rs
  - domain/workflows/crates/workflow/src/start.rs
  - domain/workflows/crates/workflow/src/submission.rs
reviewed:
  domain/workflows/crates/workflow/src/claim.rs: 7f17c4920465ddd0
  domain/workflows/crates/workflow/src/consolidation.rs: 294de77ba18552f3
  domain/workflows/crates/workflow/src/start.rs: 372e850e979ccb5f
  domain/workflows/crates/workflow/src/submission.rs: f35291fe17c1a990
---
# Review a change before applying it

## What

The owner can inspect a proposed change without giving up the current checkout.

## How

The owner selects a workflow. The host assigns agents to groups. Each editing group works in a separate worktree. The agent submits evidence. Stopslop checks each task output and captures a Git snapshot. A coordinator consolidates the stage. If contributions conflict, resolve them in the coordinator’s checkout. Resuming records that resolution before merging the next contribution. The owner inspects the final diff. If the owner declines, the checkout stays unchanged. Otherwise the owner requests application. If a local change conflicts, Stopslop stops. A clean application leaves the changes unstaged.

## Why

Only the reviewed snapshot can enter the checkout. The owner still decides what belongs in the project.