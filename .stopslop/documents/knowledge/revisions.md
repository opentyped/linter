---
template: use-case
directory: domain/knowledge
dependencies:
  files:
  - domain/knowledge/crates/knowledge/src/files.rs
  - domain/knowledge/crates/knowledge/src/flows.rs
  - domain/knowledge/crates/knowledge/src/manage.rs
  - domain/knowledge/crates/knowledge/src/ontologies.rs
  - domain/knowledge/crates/knowledge/src/project.rs
reviewed:
  domain/knowledge/crates/knowledge/src/files.rs: 77abfd6de2ea59da
  domain/knowledge/crates/knowledge/src/flows.rs: b9a254aea2c72754
  domain/knowledge/crates/knowledge/src/manage.rs: 1ba006a26fe88840
  domain/knowledge/crates/knowledge/src/ontologies.rs: 6204ea0642a00944
  domain/knowledge/crates/knowledge/src/project.rs: 48e362545e2bb634
---
# Try a different design safely

## What

An owner can explore a graph alternative and return to a named version.

## How

Save a revision to preserve the graph, notes, code links and the ontology used to interpret them. Copy that graph to try an alternative. The copy has a new name. For example, copying Storage as Storage v2 leaves a step that visits `Storage / Run` pointing at the original graph.

A saved revision stays readable even after its ontology changes. Before restoring, compare the snapshot with the working graph. Stopslop checks both revisions, validates the graph against the current ontology and verifies the nodes required by flows. An incompatible change leaves the working graph untouched.

## Why

Restoring one graph keeps other graphs, shared definitions and independent processes intact. Check earlier evidence against current documents and code.