---
template: concepts
directory: domain/indexing/crates/graph
dependencies:
  directories:
  - domain/indexing/crates/graph
reviewed:
  domain/indexing/crates/graph: 33e1a2c38ba8bf34
---
# Project declarations and references

## Entities

| Entity | Definition | Parts |
| --- | --- | --- |
| `File` | A project file with its indexed code. | — |
| `FileId` | A file’s position in the graph’s path order. | — |
| `Name` | An expanded name with its import boundary and the extent of any unresolved suffix. | — |
| `ImportMap` | Imports by name and enclosing declaration. A separate list for each file keeps wildcard imports in source order. | `FileId` |
| `Outside` | An external package, library root or unknown source. | — |
| `Origin` | An outside name re-exported by a project module. | `Name`, `Outside` |
| `Target` | A reference destination that can distinguish the entry file from the defining file. | `FileId`, `Origin` |
| `ParamType` | A parameter’s project, external or unknown type. | — |
| `Types` | A declaration’s signature and ownership links. | `ParamType`, `Target` |
| `Declaration` | A definition in source order. Its parent tells where it was written. Its owner tells which type it belongs to. | `FileId`, `Types` |
| `Reference` | A use in code or a direct manifest dependency. A call can be recorded even when its target is unknown. | `Name`, `Target` |
| `Found` | One file’s occurrences in source order, each paired with an optional reference. | `Reference` |
| `Graph` | One project’s indexed code and dependencies. | `File`, `Declaration`, `Reference` |
| `Mention` | A possible textual use of a project name. | — |
| `Unresolved` | Potential unlinked production uses by language and name. | — |
| `Tie` | A count of declaration or file-only links from one file to another. | `FileId` |
| `Ties` | Non-test links between project files. | `Tie` |
