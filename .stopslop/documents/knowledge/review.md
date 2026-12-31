---
template: use-case
directory: domain/knowledge
dependencies:
  files:
  - domain/knowledge/crates/knowledge/src/sources.rs
  - domain/knowledge/crates/ontology/src/graph.rs
  - domain/knowledge/crates/ontology/src/review.rs
reviewed:
  domain/knowledge/crates/knowledge/src/sources.rs: 6ae1fe694490d0d5
  domain/knowledge/crates/ontology/src/graph.rs: e7ffeec121b2cc8b
  domain/knowledge/crates/ontology/src/review.rs: 474770472c64ebb7
---
# Check a relationship against the Goal

## What

A developer needs to distinguish an agreed requirement from a new interpretation before a change starts.

## How

The agent cites the Goal to support a relationship. Stopslop checks the quotation. If the words do not match, Stopslop rejects the edit. Stopslop compares valid submissions with the active claims. If another reading conflicts, Stopslop holds the relationship for review. Otherwise Stopslop records the relationship.

Check that supported links connect the graph. Placing two nodes in a container cannot establish a relationship. A disputed link cannot be the only connection between groups. Ideas without sources stay proposals. The developer reconciles competing explanations.

## Why

Owners settle competing readings. A proposal stays out of the overview. A flow needs separate evidence for its order and outcomes.