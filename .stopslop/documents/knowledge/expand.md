---
template: use-case
directory: '.'
dependencies:
  files:
  - domain/knowledge/crates/knowledge/src/verify.rs
  - domain/workflows/crates/workflow/src/verify/graph.rs
  - domain/workflows/crates/workflow/src/verify/resources.rs
  - domain/workflows/workflow/skills/representation/ontology.yml
  - domain/workflows/workflow/skills/representation/overview.yml
  - domain/workflows/workflow/tasks/design/ontology.yml
  - domain/workflows/workflow/tasks/evaluate/overview.yml
  - domain/workflows/workflow/workflows/knowledge.yml
reviewed:
  domain/knowledge/crates/knowledge/src/verify.rs: 2a63db03c4f975b7
  domain/workflows/crates/workflow/src/verify/graph.rs: 278fa1583b58bcf9
  domain/workflows/crates/workflow/src/verify/resources.rs: 3d7b789e625e0933
  domain/workflows/workflow/skills/representation/ontology.yml: 72756e2ae12f05c3
  domain/workflows/workflow/skills/representation/overview.yml: bae1ca6c2aa6daaf
  domain/workflows/workflow/tasks/design/ontology.yml: 938df7e2ad8a6eff
  domain/workflows/workflow/tasks/evaluate/overview.yml: 8b81110eb41ed5eb
  domain/workflows/workflow/workflows/knowledge.yml: c72c5ff18d888ded
---
# Expand a knowledge graph from the Goal

## What

The graph answers one question about a capability the owner cares about.

## How

Read the Goal, requirements and relevant `knowledge-graph` skills. Give two independent designers the same examples and constraints. Have each propose types, responsibilities and relationships before reading the current design.

Compare their predictions with an ordinary case, an exception and existing ontologies. Choose one ontology for the graph. Other graphs can reuse it. Follow each missing link to evidence. Resolve material ambiguities with the owner.

Use the ontology’s groups and display rules. Order the overview. Save flows separately and link nodes and steps to code. Replay each scenario. Check the saved graph revision and ask a new reader to explain the result.

## Why

A reader can see why a change to one input changes the outcome.