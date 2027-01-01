---
template: concepts
directory: domain/linting/crates/spec
dependencies:
  directories:
  - domain/linting/crates/spec
reviewed:
  domain/linting/crates/spec: f448bc7fcf2130ca
---
# Specification rules and layer placement

## Entities

| Entity | Definition | Parts |
| --- | --- | --- |
| `Directive` | A top-level KDL node with its section and attached comments during formatting. | — |
| `Statement` | A directive or nested setting with its source line and values for display. | — |
| `Mistake` | A located spec error. | — |
| `Address` | A module location and declaration line. | — |
| `Module` | A language or named rule declaration. | — |
| `Permission` | One permitted command prefix. | — |
| `Rule` | A named module with permissions. | `Address`, `Permission` |
| `Rules` | Rules in declaration order. | `Rule` |
| `Globs` | Ordered path patterns. | — |
| `Scope` | An ignore, test or exception selection. | `Globs` |
| `Level` | A layer’s architectural rank. | — |
| `Description` | Layer purpose and optional stated level. | `Level` |
| `Layer` | A nested path group with effective level. | `Description`, `Level`, `Globs` |
| `Layers` | Sibling layers in priority order. | `Layer` |
| `Chain` | Layer names from outermost inward. | — |
| `Check` | One configured rule use. | `Chain`, `Scope` |
| `Connection` | A directed runtime call and transport. | — |
| `Spec` | The interpreted project configuration. | `Address`, `Rules`, `Layer`, `Connection`, `Check`, `Scope` |
| `File` | A plain or stem-sharing placement candidate. | — |
| `Files` | Candidates in one scope. | `File` |
| `Instance` | One concrete layer match. | `Chain`, `Level` |
| `Places` | File placements in path order. | `Files`, `Instance` |
| `Overlap` | Competing sibling claims. | `Chain` |
| `Vacancy` | An unmatched layer pattern. | `Chain` |
| `Added` | An insertion result or existing declaration. | — |
| `DigestMap` | Module digests by URL. | — |
| `Lock` | Spec digest and remote pins. | `DigestMap` |
| `Glossary` | Keyword and source directive definitions. | — |
