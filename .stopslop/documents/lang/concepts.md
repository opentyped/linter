---
template: concepts
directory: domain/parsing/crates/lang
dependencies:
  directories:
  - domain/parsing/crates/lang
reviewed:
  domain/parsing/crates/lang: d20d40f0e0df98bb
---
# Language definitions and file syntax

## Entities

| Entity | Definition | Parts |
| --- | --- | --- |
| `Grammar` | A pinned parser grammar for specific extensions. | — |
| `Query` | Shared syntax patterns and coverage limits. | — |
| `ModuleSystem` | Name, path and scope conventions. | — |
| `Packaging` | Package discovery and reader settings. | — |
| `Definition` | A language’s unloaded specification. | `Grammar`, `Query`, `ModuleSystem`, `Packaging` |
| `Dialect` | A loaded grammar with its compiled query. | — |
| `Language` | A definition with ordered dialects. | `Definition`, `Dialect` |
| `Source` | Declaration and name spans with the leading line. | — |
| `Visibility` | A declaration’s access level. | — |
| `Signature` | Calling, ownership and type information. | — |
| `Declaration` | A file or a definition within it. | `Source`, `Visibility`, `Signature` |
| `Piece` | A syntax fragment within a declaration. | — |
| `Name` | A possibly rooted path with an optional member. | — |
| `Location` | A line and byte range. | — |
| `Callees` | A file’s syntactic callee spans indexed by end byte. | — |
| `Reference` | One unresolved name use with its role and whether this occurrence is called. | `Name`, `Location` |
| `ImportSource` | Path and selection locations before aliasing. | `Location` |
| `Binding` | Names an import introduces. | `Name` |
| `Import` | One path from an expanded import. | `Name`, `ImportSource`, `Binding` |
| `Include` | A path relative to the source file. Trim the original text and replace each run of whitespace with one space. | — |
| `Links` | A file’s unresolved dependencies. | `Reference`, `Import`, `Include` |
| `LocalMap` | Scopes, receivers and implementation targets by declaration. | — |
| `ExportMap` | Local names behind aliases and default exports. | — |
| `Comment` | A comment’s starting line, text and covered lines. Trim the text, then remove the configured closing delimiter. Keep the opening delimiter and any space before the closing one. | — |
| `Unit` | One file’s syntax and unresolved names. | `Declaration`, `Piece`, `Links`, `LocalMap`, `ExportMap`, `Comment` |
