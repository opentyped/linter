---
template: requirements
directory: '.'
dependencies:
  files:
  - domain/knowledge/crates/knowledge/src/catalog.rs
  - domain/knowledge/crates/knowledge/src/files.rs
  - domain/knowledge/crates/knowledge/src/flows.rs
  - domain/knowledge/crates/knowledge/src/ontologies.rs
  - domain/knowledge/ontologies/database.yaml
  - domain/workflows/crates/workflow/src/library.rs
reviewed:
  domain/knowledge/crates/knowledge/src/catalog.rs: 86f218e4ebf559d2
  domain/knowledge/crates/knowledge/src/files.rs: 9f35176722ec66e4
  domain/knowledge/crates/knowledge/src/flows.rs: b9a254aea2c72754
  domain/knowledge/crates/knowledge/src/ontologies.rs: 6204ea0642a00944
  domain/knowledge/ontologies/database.yaml: bf7d4039d10bbd8f
  domain/workflows/crates/workflow/src/library.rs: 4910fb273e26dbdc
---
# What another checkout receives

## What it is given

A maintainer commits the reviewed project changes. Another developer checks out that revision with Stopslop installed.

## What it gives back

- `.stopslop/documents/` holds the Goal and requirements. A template sets the document structure. `.stopslop/annotations/` holds feedback about code.
- Use the built-in Code and Database ontologies directly. Copy the exact graph name from `knowledge_graphs` when opening a project graph. Save project vocabularies and overrides in `.stopslop/ontologies/`. Saving or removing an override requires every affected graph to fit the resulting definition.
- `.stopslop/kg/` holds one YAML file per graph. A graph names one ontology and contains entities, relationships, questions, notes and code references. A named revision preserves the graph and its ontology in `kg/<graph>/<revision>.yaml.gz`.
- `.stopslop/flows/` holds one YAML file per process, including its notes and code links. Each step names a graph and an entity. Steps may visit different graphs.
- The specification defines layers and rules. The lock pins the specification and remote modules.
- Stopslop supplies built-in skills, tasks, templates and workflows, even in a checkout with no local database. A project can add a definition or replace one by ID. Removing an override restores the built-in definition. A copied task that still names a retired skill uses its replacement unless the project supplies the old ID. Skill tags travel with their YAML. The local search index can be rebuilt.

## Rules

A skill guides a decision. A task declares the evidence to deliver. Each group orders tasks for one agent. A stage can run several groups from a common baseline. A workflow orders its stages. Changes apply to new runs. Saved runs keep the definitions and review steps they started with.

## No requirements

A commit excludes `.stopslop/local/`. The next developer supplies the agent host. No private chat or local workspace is required to read the accepted design.