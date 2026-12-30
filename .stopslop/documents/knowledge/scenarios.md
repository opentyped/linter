---
template: use-case
directory: domain/knowledge
dependencies:
  files:
  - domain/knowledge/crates/knowledge/src/view.rs
  - domain/knowledge/crates/ontology/src/flow.rs
reviewed:
  domain/knowledge/crates/knowledge/src/view.rs: e4bcd7ac3901c3e0
  domain/knowledge/crates/ontology/src/flow.rs: af1f0a4ede379beb
---
# Compare a rule with a procedure

## What

A maintainer can see what a decision requires and what a proposed procedure would do.

## How

The agent selects a relationship. A policy check evaluates the supplied facts. A missing fact can leave the rule undecided. For a procedure the agent chooses a scenario. Stopslop verifies the cited wording. If a source changed, Stopslop blocks the simulation. Otherwise the simulator visits the steps and reports an outcome. The maintainer compares the trace with actual behavior.

## Why

A graph can say who approves a change without saying when approval happens. A simulation leaves the checkout and the application untouched.