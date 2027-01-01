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
  domain/workflows/crates/workflow/src/claim.rs: 369ad403fadce6a8
  domain/workflows/crates/workflow/src/consolidation.rs: 294de77ba18552f3
  domain/workflows/crates/workflow/src/start.rs: 372e850e979ccb5f
  domain/workflows/crates/workflow/src/submission.rs: c22aca61a6282835
---
# Review a change before applying it

## What

The owner can inspect a proposed change without giving up the current checkout.

## How

The host assigns one agent per group. Writers edit isolated checkouts. Stopslop verifies each task and captures the changes. A single group finishes the stage directly. After parallel work the main agent selects a proposal or reviews the combined patch. If a merge stops, resolve the conflict in the review checkout. Reclaim it with the same agent to resume.

The owner inspects the final diff. Declining leaves the checkout unchanged. Applying stops on conflicting local edits. A clean application leaves changes unstaged.

## Why

Only the reviewed snapshot can enter the checkout. The owner still decides what belongs in the project.