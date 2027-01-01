---
template: use-case
directory: domain/workflows/crates/workflow
dependencies:
  files:
  - domain/workflows/crates/workflow/src/start.rs
  - domain/workflows/crates/workflow/src/submission.rs
  - domain/workflows/crates/workflow/src/verify/approval.rs
  - domain/workflows/crates/workflow/src/verify/graph.rs
  - domain/workflows/crates/workflow/src/verify/resources.rs
reviewed:
  domain/workflows/crates/workflow/src/start.rs: c9ffa7dddb186684
  domain/workflows/crates/workflow/src/submission.rs: 9d7e1215b9a23b3e
  domain/workflows/crates/workflow/src/verify/approval.rs: 7ecea32e4300ebe2
  domain/workflows/crates/workflow/src/verify/graph.rs: 278fa1583b58bcf9
  domain/workflows/crates/workflow/src/verify/resources.rs: 3d7b789e625e0933
---
# Approve a project boundary

## What

The project owner decides which rules become policy.

## How

Review the Goal, examples, specification and lock. Approve that version in the UI or terminal. A stale digest blocks approval. Skip the review stage only if policy and pins match the baseline. A restart needs fresh approval.

Reproduce the approved text. Submit each use case once with its saved revision. Inspect the diff. For design changes, match the graph name and revision to the working YAML. Start each later stage from the last reported graph revision. Check the agreed ontology and every flow that visits the graph. Its cited documents and code must still match when applied. If local edits alter the reviewed Goal, specification or lock, application stops. Review edits before retrying.

## Why

Approval of a proposal and permission to change the working tree are separate decisions.