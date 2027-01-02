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
  domain/workflows/crates/workflow/src/verify/graph.rs: d4dc90c3d1bc92c1
  domain/workflows/crates/workflow/src/verify/resources.rs: d4384d6564524ee9
  domain/workflows/workflow/skills/representation/ontology.yml: 72756e2ae12f05c3
  domain/workflows/workflow/skills/representation/overview.yml: bae1ca6c2aa6daaf
  domain/workflows/workflow/tasks/design/ontology.yml: dd25a6176bb95c83
  domain/workflows/workflow/tasks/evaluate/overview.yml: 1b65be9d6452c0d9
  domain/workflows/workflow/workflows/knowledge.yml: e180ad5727d196cd
---
# Expand a knowledge graph from the Goal

## What

The graph answers one question about a capability the owner cares about.

## How

Read the Goal, requirements and relevant `knowledge-graph` skills. Give two independent designers the same examples and constraints. Have each propose types, responsibilities and relationships before reading the current design.

Compare their predictions with an ordinary case, an exception and existing ontologies. Report the graph and ontology names exactly. Explain the choice separately. Follow each missing link to evidence. Resolve material ambiguities with the owner.

Use the ontology’s groups and display rules. Order the overview. Save flows separately and link nodes and steps to code. Replay each scenario. Check the saved graph revision and ask a new reader to explain the result.

## Why

A reader can see why a change to one input changes the outcome.