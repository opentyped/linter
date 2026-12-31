---
template: use-case
directory: '.'
dependencies:
  files:
  - domain/knowledge/crates/knowledge/src/verify.rs
  - domain/workflows/crates/workflow/src/verify/resources.rs
  - domain/workflows/workflow/skills/representation/ontology.yml
  - domain/workflows/workflow/skills/representation/overview.yml
  - domain/workflows/workflow/tasks/design/ontology.yml
  - domain/workflows/workflow/tasks/evaluate/overview.yml
  - domain/workflows/workflow/workflows/knowledge.yml
reviewed:
  domain/knowledge/crates/knowledge/src/verify.rs: 2a63db03c4f975b7
  domain/workflows/crates/workflow/src/verify/resources.rs: 00737158e71d49de
  domain/workflows/workflow/skills/representation/ontology.yml: 02bfda534f62799d
  domain/workflows/workflow/skills/representation/overview.yml: 27e4856da5f75b6b
  domain/workflows/workflow/tasks/design/ontology.yml: 97381278ed1a182d
  domain/workflows/workflow/tasks/evaluate/overview.yml: f598c5492da42422
  domain/workflows/workflow/workflows/knowledge.yml: c72c5ff18d888ded
---
# Expand a knowledge graph from the Goal

## What

The graph answers one question about a capability the owner cares about.

## How

Read the Goal and requirements. Give two independent designers the same examples and constraints. Have each propose types, responsibilities and relationships before reading the current design.

Compare their predictions with an ordinary case, an exception and the existing ontologies. Choose one ontology and one named graph. Follow a missing connection to evidence. Ask the owner about material ambiguities. Add supported links until the graph answers the question.

Group related entities in containers. Order the overview. Save flows separately. Link nodes and steps to code and replay each scenario. Ask a new reader to explain the result and spot the next gap.

## Why

A reader can see why a change to one input changes the outcome.