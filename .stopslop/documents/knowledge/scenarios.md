---
template: use-case
directory: domain/knowledge
dependencies:
  files:
  - domain/knowledge/crates/knowledge/src/flows.rs
  - domain/knowledge/crates/knowledge/src/flows/process.rs
  - domain/knowledge/crates/knowledge/src/flows/read.rs
  - domain/knowledge/crates/knowledge/src/view.rs
  - domain/knowledge/crates/ontology/src/flow.rs
  - domain/workflows/crates/workflow/src/cleanup.rs
  - domain/workflows/workflow/skills/behavior/procedures.yml
  - schema.sql
reviewed:
  domain/knowledge/crates/knowledge/src/flows.rs: b9a254aea2c72754
  domain/knowledge/crates/knowledge/src/flows/process.rs: a25a84343bb714b2
  domain/knowledge/crates/knowledge/src/flows/read.rs: fb33ead319c97778
  domain/knowledge/crates/knowledge/src/view.rs: f11c59c205a42715
  domain/knowledge/crates/ontology/src/flow.rs: 298c13593d87b652
  domain/workflows/crates/workflow/src/cleanup.rs: af240cffeac64f07
  domain/workflows/workflow/skills/behavior/procedures.yml: de7983bb8e5af9ba
  schema.sql: e399f0eac1267fdf
---
# Compare a rule with a procedure

## What

A maintainer can compare what a rule requires with what a proposed procedure would do.

## How

Use the `knowledge-graph` skills to check the rule against the evidence. Missing approval leaves the decision open. An explicit refusal settles it.

Choose a flow scenario. The flow defines the order, assignments and branches. If the cited document changes, review the citation before simulation can resume.

For example, a cleanup flow could visit **Forget a run** in Code, then `workflow_run` and `log` in Database. Each step points to one entity in a named graph.

Try it in a disposable project. Cancel with unsaved edits. Both the edits and the run should remain. A clean cancellation keeps history. Forget the closed run. Log entries survive.

## Why

Simulation predicts a result without changing rows. The real operation tests that prediction.