---
template: concepts
directory: domain/linting/crates/host
dependencies:
  files:
  - domain/linting/rule.wit
  directories:
  - domain/linting/crates/host
reviewed:
  domain/linting/crates/host: 3b3a0dd0f8aab6e0
  domain/linting/rule.wit: 269218b3923e6f7c
---
# Rule checks, exceptions and findings

## Entities

| Entity | Definition | Parts |
| --- | --- | --- |
| `Repository` | The checked snapshot and spec revision. | — |
| `Module` | A rule component and program permissions. | — |
| `ModuleMap` | Loaded components by rule name. | `Module` |
| `guest::code::Code` | A rule’s view of declarations, references and their targets in the checked repository. | `Repository` |
| `Guest` | One check’s sandbox. | `guest::code::Code` |
| `contract::Request` | Settings and files across layer instances. | — |
| `contract::Finding` | A violation reported by a rule. | — |
| `contract::Attribution` | A finding with optional reference positions. | `contract::Finding` |
| `Verdict` | Attributed findings and permissions used. | `contract::Attribution` |
| `Allow` | A justified source exception. | — |
| `Allows` | Valid directives in source order. | `Allow` |
| `Excepts` | One check’s exception patterns and excused paths. | — |
| `Fault` | A host-detected parse or spec problem. | — |
| `host::Finding` | A located rule or host diagnostic. | — |
| `Call` | A declared runtime call with indexed endpoints. | — |
| `Connections` | Resolved calls and endpoint diagnostics. | `Call`, `host::Finding` |
| `Report` | Open findings, exceptions and skipped rules. | `host::Finding` |
| `Inspection` | A scoped report identifying rules with untraced findings. | `Report` |
