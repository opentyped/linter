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
  domain/workflows/crates/workflow/src/start.rs: 372e850e979ccb5f
  domain/workflows/crates/workflow/src/submission.rs: c22aca61a6282835
  domain/workflows/crates/workflow/src/verify/approval.rs: 7dfe4efd829c815e
  domain/workflows/crates/workflow/src/verify/resources.rs: 00737158e71d49de
---
# Approve a project boundary

## What

The project owner decides which rules become policy.

## How

Review the Goal, examples, specification and lock. Approve that version in the UI or terminal. A stale digest blocks approval. Skip conditional review only when policy and pins stay unchanged. A restart needs fresh approval.

The agent reproduces the approved text. Inspect the final diff. For a design change, check the reported graph name and revision against the working YAML. Each later stage must start from the last reported graph revision. Check the agreed ontology and every flow that visits the graph. Its cited documents and code must still match when applied. If local edits alter the reviewed Goal, specification or lock, application stops. Review those edits before retrying.

## Why

Approval of a proposal and permission to change the working tree are separate decisions.