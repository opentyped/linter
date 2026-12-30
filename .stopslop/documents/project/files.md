---
template: requirements
directory: '.'
dependencies:
  files:
  - domain/knowledge/crates/knowledge/src/files.rs
  - domain/workflows/crates/workflow/src/library.rs
reviewed:
  domain/knowledge/crates/knowledge/src/files.rs: acf1cd622dad7cff
  domain/workflows/crates/workflow/src/library.rs: 6368ef37886451a1
---
# What another checkout receives

## What it is given

A maintainer commits the reviewed project changes. Another developer checks out that revision with Stopslop installed.

## What it gives back

- `.stopslop/documents/` holds the Goal and requirements. A template sets the document structure. `.stopslop/annotations/` holds feedback about code.
- `.stopslop/kg/` holds each working graph in YAML. A graph carries relationships, policies, questions, flows, notes and code references. A named revision preserves that graph as compressed YAML.
- The specification defines layers and rules. The lock pins the specification and remote modules.
- Stopslop supplies built-in skills, tasks, templates and workflows, even in a checkout with no local database. A project can add a definition or replace one by ID. Removing an override restores the built-in definition.

## Rules

A skill guides a decision. A task declares the evidence to deliver. A group orders tasks for one agent. A stage runs groups from a common baseline. A workflow orders its stages. Changing a definition affects later runs. An active run keeps its frozen definition.

## No requirements

A commit excludes `.stopslop/local/`. The next developer supplies the agent host. No private chat or local workspace is required to read the accepted design.