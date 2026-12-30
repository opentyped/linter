---
template: use-case
directory: domain/knowledge
dependencies:
  files:
  - domain/knowledge/crates/knowledge/src/sources.rs
  - domain/knowledge/crates/ontology/src/graph.rs
reviewed:
  domain/knowledge/crates/knowledge/src/sources.rs: f970bd519242ea00
  domain/knowledge/crates/ontology/src/graph.rs: 0d83dbde56c46643
---
# Check a relationship against the Goal

## What

A developer needs to distinguish an agreed requirement from a new interpretation before a change starts.

## How

The agent reads the Goal. The agent submits a relationship with a quotation. Stopslop checks the quotation. If the words do not match, Stopslop rejects the edit. Stopslop compares valid submissions with the active claims. If another reading conflicts, Stopslop holds the relationship for review. Otherwise Stopslop records the relationship.

The developer resolves disagreements. An idea without documentary support stays a proposal. If two proposals give different reasons for the same relationship, the developer decides how to combine them.

## Why

The Goal leaves design decisions with people. Presenting an agent’s suggestion as an agreed requirement could steer every subsequent change in the wrong direction.