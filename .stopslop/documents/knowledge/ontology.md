---
template: use-case
directory: '.'
dependencies:
  files:
  - domain/knowledge/crates/knowledge/src/catalog.rs
  - domain/knowledge/crates/knowledge/src/ontologies.rs
  - domain/knowledge/crates/knowledge/src/questions.rs
  - domain/knowledge/crates/ontology/src/graph.rs
  - domain/knowledge/crates/ontology/src/schema.rs
  - domain/knowledge/crates/ontology/src/schema/fields.rs
  - domain/knowledge/crates/ontology/src/schema/property.rs
  - domain/knowledge/ontologies/code.yaml
  - domain/knowledge/ontologies/database.yaml
  directories:
  - apps/stopslop/ui/src/pages/ontology
reviewed:
  apps/stopslop/ui/src/pages/ontology: 905c7f6d5643c92c
  domain/knowledge/crates/knowledge/src/catalog.rs: 86f218e4ebf559d2
  domain/knowledge/crates/knowledge/src/ontologies.rs: 6204ea0642a00944
  domain/knowledge/crates/knowledge/src/questions.rs: 07ab394addc24389
  domain/knowledge/crates/ontology/src/graph.rs: e7ffeec121b2cc8b
  domain/knowledge/crates/ontology/src/schema.rs: 7ca642cc69df6d57
  domain/knowledge/crates/ontology/src/schema/fields.rs: 3b9eccd88dc75191
  domain/knowledge/crates/ontology/src/schema/property.rs: f00462489e07a4ab
  domain/knowledge/ontologies/code.yaml: d3e6410ba5933c99
  domain/knowledge/ontologies/database.yaml: bf7d4039d10bbd8f
---
# Choose a vocabulary before adding facts

## What

An ontology defines the types and relationships allowed in a graph. Containers group related entities under the same rules.

## How

Choose **Code** to trace entry points. Both CLI `workflow start` and MCP `workflow_start` start a run. Choose **Database** to see what survives deletion. A foreign key can cascade. A join alone cannot.

In **Graph display**, choose a card type. Use a parent relationship to group cards, a child relationship for rows and links between cards. A manual container takes priority. Database uses tables as cards and columns as rows.

Editing a built-in creates a project override. Saving checks each dependent graph.

## Why

Removing one route can leave other entry points available. Deleting a row can leave its log entries intact.