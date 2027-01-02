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
  domain/workflows/crates/workflow/src/start.rs: 430235dc57e7521c
  domain/workflows/crates/workflow/src/submission.rs: 205e2aa49bb96387
  domain/workflows/crates/workflow/src/verify/approval.rs: 1901175d479a8c27
  domain/workflows/crates/workflow/src/verify/graph.rs: d4dc90c3d1bc92c1
  domain/workflows/crates/workflow/src/verify/resources.rs: d4384d6564524ee9
---
# Approve a project boundary

## What

The project owner decides which rules become policy.

## How

Review the Goal, proposed guidance, examples, specification and lock. Approve that version in the UI or terminal. A stale digest blocks approval. Skip a policy review only when policy and pins match the baseline. Restarting needs fresh approval, even with the same task names.

Save the exact approved text under its agreed document ID. Submit each use case once with its saved revision. Inspect the diff. For design changes, match the graph and revision to the working YAML. Start each stage from the last reported revision. Check the ontology and every related flow. If local edits change approved content or cited evidence, review the edits before retrying.

## Why

Approval of a proposal and permission to change the working tree are separate decisions.