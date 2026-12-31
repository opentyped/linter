---
template: requirements
directory: '.'
dependencies:
  files:
  - domain/knowledge/crates/knowledge/src/files.rs
  - domain/knowledge/crates/knowledge/src/flows.rs
  - domain/knowledge/crates/knowledge/src/ontologies.rs
  - domain/knowledge/ontologies/database.yaml
  - domain/workflows/crates/workflow/src/library.rs
reviewed:
  domain/knowledge/crates/knowledge/src/files.rs: 77abfd6de2ea59da
  domain/knowledge/crates/knowledge/src/flows.rs: b9a254aea2c72754
  domain/knowledge/crates/knowledge/src/ontologies.rs: 6204ea0642a00944
  domain/knowledge/ontologies/database.yaml: ad36fb3c262f3b06
  domain/workflows/crates/workflow/src/library.rs: 6368ef37886451a1
---
# What another checkout receives

## What it is given

A maintainer commits the reviewed project changes. Another developer checks out that revision with Stopslop installed.

## What it gives back

- `.stopslop/documents/` holds the Goal and requirements. A template sets the document structure. `.stopslop/annotations/` holds feedback about code.
- `.stopslop/ontologies/` holds project vocabularies and overrides. Stopslop ships Database. A project may use it without copying it. Saving an override checks every graph using it. Removing it restores the built-in definition only if those graphs still fit.
- `.stopslop/kg/` holds one YAML file per graph. A graph names one ontology and contains entities, relationships, questions, notes and code references. A named revision preserves the graph and its ontology in `kg/<graph>/<revision>.yaml.gz`.
- `.stopslop/flows/` holds one YAML file per process. Steps refer to graph nodes by graph and entity name. Flow notes and code references stay with the process.
- The specification defines layers and rules. The lock pins the specification and remote modules.
- Stopslop supplies built-in skills, tasks, templates and workflows, even in a checkout with no local database. A project can add a definition or replace one by ID. Removing an override restores the built-in definition.

## Rules

A skill guides a decision. A task declares the evidence to deliver. A group orders tasks for one agent. A stage runs groups from a common baseline. A workflow orders its stages. Changing a definition affects later runs. An active run keeps its frozen definition.

## No requirements

A commit excludes `.stopslop/local/`. The next developer supplies the agent host. No private chat or local workspace is required to read the accepted design.