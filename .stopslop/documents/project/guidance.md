---
template: use-case
directory: '.'
dependencies:
  files:
  - apps/stopslop/src/api/routes/knowledge/notes.rs
  - domain/knowledge/crates/knowledge/src/changes.rs
  - domain/workflows/workflow/skills/process/conventions.yml
  - domain/workflows/workflow/skills/structure/api.yml
reviewed:
  apps/stopslop/src/api/routes/knowledge/notes.rs: d2a22475d0ea4f89
  domain/knowledge/crates/knowledge/src/changes.rs: 9044c016b15c3a30
  domain/workflows/workflow/skills/process/conventions.yml: 1f57b76de8fe3a2e
  domain/workflows/workflow/skills/structure/api.yml: 7716198f85f0ab39
---
# Turn a correction into guidance

## What

An owner can correct a recurring mistake once and judge whether the next agent learned from it.

## How

Read the owner’s note on a node, relationship or flow step. Compare it with earlier cases. Keep a single exception local. For a recurring mistake, check which lessons the agent received. Search the affected domain. For an endpoint, try `api` and `transport`. Propose a clearer example or an enforceable rule with a passing case and a counterexample. Wait for owner approval before changing guidance. Have a fresh agent try a different case and check the result.

## Why

A missing request type on two endpoints might justify a rule. A route registration helper takes no request. The rule must leave it alone. Compare the proposed rule with both examples before sharing it with another agent.