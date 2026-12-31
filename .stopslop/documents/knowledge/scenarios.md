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
  - domain/workflows/workflow/skills/behavior/procedures.yml
reviewed:
  domain/knowledge/crates/knowledge/src/flows.rs: b9a254aea2c72754
  domain/knowledge/crates/knowledge/src/flows/process.rs: a25a84343bb714b2
  domain/knowledge/crates/knowledge/src/flows/read.rs: fb33ead319c97778
  domain/knowledge/crates/knowledge/src/view.rs: f11c59c205a42715
  domain/knowledge/crates/ontology/src/flow.rs: 298c13593d87b652
  domain/workflows/workflow/skills/behavior/procedures.yml: 2fec3c47e3be38ed
---
# Compare a rule with a procedure

## What

A maintainer can see what a decision requires and what a proposed procedure would do.

## How

Check a policy against the available evidence. A missing input can leave the rule undecided.

Choose a scenario for a flow. Each step points to an entity in a named graph. A deletion might visit a statement in Storage and a table in Retention. The flow has its own citation, order, assignments and branches. A changed source blocks simulation until reviewed.

Follow the trace and compare it with real behavior. For example, delete a run in a disposable database. Check which history rows disappear and whether an existing log entry remains.

## Why

The simulation predicts the result without changing any rows. A real example checks whether the implementation matches that prediction.