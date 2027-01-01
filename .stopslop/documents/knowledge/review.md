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
  domain/knowledge/crates/ontology/src/graph.rs: 946d8c976da4816e
  domain/knowledge/crates/ontology/src/review.rs: c64c04dd8c5e2736
---
# Check a relationship against the Goal

## What

A developer needs to distinguish an agreed requirement from a new interpretation before a change starts.

## How

The agent cites the Goal to support a relationship. Stopslop checks the quotation. If the words do not match, Stopslop rejects the edit. Both readings must use declared entities with matching meanings. Stopslop compares them and holds a conflicting reading for review. The owner chooses which to keep.

Check that supported links connect the graph. Placing two nodes in a container cannot establish a relationship. A disputed link cannot be the only connection between groups. Ideas without sources stay proposals. A disputed prerequisite leaves permission unresolved.

## Why

Owners settle competing readings. A proposal stays out of the overview. A flow needs separate evidence for its order and outcomes.