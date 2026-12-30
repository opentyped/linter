---
template: use-case
directory: '.'
dependencies:
  files:
  - apps/stopslop/src/api/routes/knowledge.rs
  - domain/workflows/workflow/skills/structure/api.yml
reviewed:
  apps/stopslop/src/api/routes/knowledge.rs: d37ac0a55ff61469
  domain/workflows/workflow/skills/structure/api.yml: add5fcb524ccb44b
---
# Turn a correction into guidance

## What

An owner can correct a recurring mistake once and judge whether the next agent learned from it.

## How

The agent compares the correction with earlier examples. For a single local exception the agent keeps the feedback local. For a recurring mistake the agent proposes a skill or rule with a passing example and a counterexample. The owner reviews the proposal. Without approval the guidance stays unchanged. After approval the maintainer updates the guidance. A fresh agent tries a different case. The reviewer checks the result.

## Why

A missing request type on two endpoints might justify a rule. A route registration helper takes no request. The rule must leave it alone. The goal is fewer repeated corrections without losing useful exceptions.