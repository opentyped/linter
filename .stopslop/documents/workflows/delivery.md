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
  domain/workflows/crates/workflow/src/claim.rs: 16c084deef711b58
  domain/workflows/crates/workflow/src/consolidation.rs: 294de77ba18552f3
  domain/workflows/crates/workflow/src/start.rs: c9ffa7dddb186684
  domain/workflows/crates/workflow/src/submission.rs: 9d7e1215b9a23b3e
---
# Review a change before applying it

## What

The owner can inspect a proposed change without giving up the current checkout.

## How

Start from a frozen plan. Readers share a checkout. Each writer has a private copy. Stopslop verifies each task and captures the changes. A single group finishes its stage when its last task passes. A full run ends in owner review if the final snapshot differs from the baseline. After parallel work the main agent selects a proposal or reviews the combined patch. If a merge stops, resolve the conflict in the review checkout. Reclaim it with the same agent to resume.

The owner inspects the final diff. Declining leaves the checkout unchanged. Applying stops on conflicting local edits. A clean application leaves changes unstaged.

## Why

Only the reviewed snapshot can enter the checkout. The owner still decides what belongs in the project.