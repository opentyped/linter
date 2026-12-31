---
template: use-case
directory: '.'
dependencies:
  files:
  - apps/stopslop/src/api/routes/knowledge.rs
  - domain/knowledge/crates/knowledge/src/changes.rs
  - domain/workflows/workflow/skills/structure/api.yml
reviewed:
  apps/stopslop/src/api/routes/knowledge.rs: d34bd0481cca1f32
  domain/knowledge/crates/knowledge/src/changes.rs: 9044c016b15c3a30
  domain/workflows/workflow/skills/structure/api.yml: add5fcb524ccb44b
---
# Turn a correction into guidance

## What

An owner can correct a recurring mistake once and judge whether the next agent learned from it.

## How

Start with the owner’s note on a node or flow step. Compare it with earlier cases. Keep a single exception local. For a recurring mistake the agent proposes a skill or rule with a passing example and a counterexample. The owner reviews the proposal. Without approval the guidance stays unchanged. After approval the maintainer updates the guidance. A fresh agent tries a different case. The reviewer checks the result.

## Why

A missing request type on two endpoints might justify a rule. A route registration helper takes no request. The rule must leave it alone. Compare the proposed rule with both examples before sharing it with another agent.