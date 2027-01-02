---
template: use-case
directory: domain/workflows
dependencies:
  files:
  - domain/workflows/crates/workflow/src/claim.rs
  - domain/workflows/crates/workflow/src/consolidation.rs
  - domain/workflows/crates/workflow/src/database/assignments.rs
  - domain/workflows/crates/workflow/src/start.rs
  - domain/workflows/crates/workflow/src/submission.rs
reviewed:
  domain/workflows/crates/workflow/src/claim.rs: 31c867395188c68c
  domain/workflows/crates/workflow/src/consolidation.rs: 6af130eccf5d74e8
  domain/workflows/crates/workflow/src/database/assignments.rs: ad000387935b83ba
  domain/workflows/crates/workflow/src/start.rs: 430235dc57e7521c
  domain/workflows/crates/workflow/src/submission.rs: 205e2aa49bb96387
---
# Review a change before applying it

## What

The owner can inspect a proposed change without giving up the current checkout.

## How

Readers share a checkout. Up to three writers hold private copies across a project. Stopslop verifies each task and captures the changes. One group advances after its final verified task. It needs no separate reviewer. A full run ends in owner review if the final snapshot differs from the baseline. The main agent reviews parallel results together or selects one proposal. If a merge stops, resolve the conflict in the review checkout. Reclaim it with the same agent to resume.

The owner inspects the final diff. Declining leaves the checkout unchanged. Applying stops on conflicting local edits. A clean application leaves changes unstaged.

## Why

Only the reviewed snapshot can enter the checkout. The owner still decides what belongs in the project.