---
template: use-case
directory: domain/workflows/crates/workflow
dependencies:
  files:
  - domain/workflows/crates/workflow/src/start.rs
  - domain/workflows/crates/workflow/src/submission.rs
  - domain/workflows/crates/workflow/src/verify/approval.rs
  - domain/workflows/crates/workflow/src/verify/resources.rs
reviewed:
  domain/workflows/crates/workflow/src/start.rs: 98d9272011a64f0d
  domain/workflows/crates/workflow/src/submission.rs: f35291fe17c1a990
  domain/workflows/crates/workflow/src/verify/approval.rs: 86a6b1ed246aae65
  domain/workflows/crates/workflow/src/verify/resources.rs: 7ae3d5e949d7ef28
---
# Approve a project boundary

## What

The project owner decides which rules become policy.

## How

Review the proposed Goal, examples, specification and lock. Approve the exact proposal in the UI or terminal. A conditional policy review skips unchanged policy. A restart needs fresh approval.

The agent reproduces the approved text. Inspect the final diff. For a design change, check the reported graph name and revision against the working YAML. Only that graph may change. Its cited documents and code must still match when applied. If local edits alter the reviewed Goal, specification or lock, application stops. Review those edits before retrying.

## Why

Approval of a proposal and permission to change the working tree are separate decisions.
