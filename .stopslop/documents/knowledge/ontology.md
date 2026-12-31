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
  apps/stopslop/ui/src/pages/ontology: a1364071bc84294f
  domain/knowledge/crates/knowledge/src/catalog.rs: 86f218e4ebf559d2
  domain/knowledge/crates/knowledge/src/ontologies.rs: 6204ea0642a00944
  domain/knowledge/crates/knowledge/src/questions.rs: 07ab394addc24389
  domain/knowledge/crates/ontology/src/graph.rs: e7ffeec121b2cc8b
  domain/knowledge/crates/ontology/src/schema.rs: d087d2d247e6c2cf
  domain/knowledge/crates/ontology/src/schema/fields.rs: 3b9eccd88dc75191
  domain/knowledge/crates/ontology/src/schema/property.rs: f00462489e07a4ab
  domain/knowledge/ontologies/code.yaml: f62a67dcf18a1608
  domain/knowledge/ontologies/database.yaml: ad36fb3c262f3b06
---
# Choose a vocabulary before adding facts

## What

An ontology defines the types and relationships allowed in a graph. Containers group related entities under the same rules.

## How

Choose **Code** to ask who can start a run. A domain owns the shared behavior. A package implements it. A program can own a local action such as scheduling an editor check. CLI `workflow start` and MCP `workflow_start` both start a run. Record which entries each client actually calls.

Choose **Database** to ask what survives deleting a run. List columns in SQL order. Use `references` for a foreign key with paired columns and update and delete actions. Use `matches` for a join such as the log’s run ID.

Editing a built-in creates a project override. Saving checks each dependent graph.

## Why

Removing one route can leave other entry points available. Deleting a row can leave its log entries intact.