---
template: concepts
directory: domain/parsing/crates/source
dependencies:
  directories:
  - domain/parsing/crates/source
reviewed:
  domain/parsing/crates/source: bec47ce9f7c5a6ed
---
# Project files and source code

## Entities

| Entity | Definition | Parts |
| --- | --- | --- |
| `Repository` | A Git working tree with its own root, index and ignore rules. Linked trees share a repository. | — |
| `Root` | The project directory and the caller’s starting directory for relative paths. | — |
| `Entry` | One path Git lists under a directory, either a file or a nested repository. | — |
| `Entries` | The sorted files and nested repositories present in one directory, with untracked paths identified. | `Entry` |
| `Installation` | An outermost directory of installed or built code and its count of listed files. | — |
| `Selection` | Two ordered lists of files to read or leave out. Custom selection also lists nested repositories as exclusions. Automatic selection skips them. | `Entry` |
| `Suite` | The caller’s test criteria plus globs based at the nearest manifest directory or project root. | — |
| `Languages` | Ordered parsers with optional package readers. The first matching language handles a file. Offline parsing loads only grammars. | — |
| `Builtins` | One runtime and the grammars from its last successful read. Each read loads the active package readers again. | — |
| `Excerpt` | Consecutive lines from one file with the number of the first line. | — |
| `File` | One selected path with its test status and syntax, plus a revision when parsed. | — |
| `Code` | One project’s files in selection order, together with package data and excluded entries. | `File`, `Entry` |
