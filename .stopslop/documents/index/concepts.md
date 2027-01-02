---
template: concepts
directory: domain/indexing/crates/index
dependencies:
  directories:
  - domain/indexing/crates/index
reviewed:
  domain/indexing/crates/index: f0b23c0f4bf5389f
---
# Code search and navigation

## Entities

| Entity | Definition | Parts |
| --- | --- | --- |
| `Storage` | The project or cache directory holding the index. | — |
| `Identity` | The open database’s filesystem identity. | — |
| `Embeddings` | The local encoder shared by code, catalog, document and annotation search. | — |
| `Inputs` | A working tree inventory with model availability and fingerprint. | — |
| `Index` | A project’s searchable snapshot and database connection. | `Storage`, `Identity`, `Embeddings` |
| `Navigator` | A handle to the last index opened for navigation. | `Index` |
| `Source` | A native subscription or polling timer with the channel that receives edits. | — |
| `Watcher` | A live index that follows source edits and storage replacements. | `Index`, `Source` |
| `Navigation` | A code search, outline, expansion or impact request that can resume at a page offset. | — |
| `Item` | One target with optional source and a role. A resolved caller has stronger evidence than a name-only match. | — |
| `Selection` | Distinct targets in request order and their matching graph roots, with no root required for a literal line. | `Item` |
| `Group` | Navigation items for one path. | `Item` |
| `CodePage` | Navigation results grouped by path, with an optional offset for the next page and a notice when results are limited. | `Group` |
| `Query` | A command-line request with caller-relative paths. | — |
| `Declaration` | A location and one-line signature. | — |
| `Declarations` | Declaration summaries with a truncation flag. | `Declaration` |
| `Caller` | `at` locates a use. `target` opens the caller’s declaration or file. | — |
| `Callee` | A resolved declaration, package or library root. | — |
| `Suite` | An affected test file. | — |
| `Consumers<Caller>` | Call sites grouped by certainty. | `Caller` |
| `Consumers<Suite>` | Test files grouped by certainty. | `Suite` |
| `Detail` | A declaration, file or single line with its whole-file revision and notes. Declarations also show dependencies. | `Declaration`, `Consumers<Caller>`, `Callee` |
| `Code` | An explored body or the reason for omission. | — |
| `Piece` | A displayed match with notes and counts of confirmed and possible uses. | `Declaration`, `Code` |
| `File` | One file’s matches in source order. | `Piece` |
| `Reference` | A confirmed link between matches, even when a parent shows the target’s code. | — |
| `Exploration` | Ranked files and links between matches. | `File`, `Reference` |
| `Dependent` | A downstream declaration at minimum distance. | `Declaration` |
| `Impact` | Confirmed dependents and possible direct callers. | `Dependent`, `Caller` |
| `Status` | Index coverage and semantic search availability. | — |
| `SearchResult` | The answer to a command-line query. | `Declarations`, `Detail`, `Exploration`, `Consumers<Caller>`, `Consumers<Suite>`, `Callee`, `Impact`, `Status` |
