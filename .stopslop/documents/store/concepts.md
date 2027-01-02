---
template: concepts
directory: domain/indexing/crates/store
dependencies:
  directories:
  - domain/indexing/crates/store
reviewed:
  domain/indexing/crates/store: 891edbd8df677f88
---
# Code snapshots and project records

## Entities

| Entity | Definition | Parts |
| --- | --- | --- |
| `Database` | Owns one SQLite connection. The code index, workflow history and logs can share a file through separate connections. | — |
| `Definitions` | Compares table names and SQL. A writer needs every expected table. A rebuild can replace a matching subset and must reject a name collision. | — |
| `Store` | The searchable code index. | `Database` |
| `Fingerprint` | The identity of a snapshot’s inputs. | — |
| `resources::Resource` | A project file with its original bytes and decoded text for guarded replacement. | — |
| `File` | An indexed source or test file. | — |
| `Files` | File paths in the last published index, independent of later filesystem changes. | `File` |
| `declaration::Id` | A definition’s snapshot-local position. | — |
| `Selector` | A qualified name and optional label that distinguish declarations in a file. The last descendant and type owner identify different relationships. | `declaration::Id` |
| `Declaration` | An indexed definition with source ranges and a reusable target. | `declaration::Id`, `Selector` |
| `reference::Target` | A declaration, package or library root. | `Declaration` |
| `Reference` | A resolved use inside a declaration. | `Declaration`, `reference::Target` |
| `Mention` | A possible use at a line. | `Declaration` |
| `dependents::Dependent` | A downstream declaration at minimum distance. | `Declaration` |
| `Document` | Search text for a file outline or declaration. | — |
| `Outline` | The searchable declarations in one source file, in nesting order. | `Declaration` |
| `Snapshot` | A complete code graph with search text and unresolved mentions. | `Fingerprint`, `Document` |
| `Template` | The sections, writing rules, size limits and optional example for one document kind. | — |
| `Links` | A document’s home and tracked files and directories. | — |
| `Hashes` | Digests by path. A scan keeps full digests and saves the first 16 characters for review. | — |
| `Evidence` | Links and their saved review digests. | `Links`, `Hashes` |
| `ReviewedDoc` | An authored Markdown body with review evidence. | `Evidence` |
| `Summary` | A document’s title, word count, revision and current review status. | `Links` |
| `Markdown` | A document’s exact saved text and review summary. Its ID selects the document independently of the title. | `Summary` |
| `DocumentList` | Project summaries and available folders. | `Summary` |
| `SourceRange` | A note’s file, directory or inclusive range of existing lines. | — |
| `Content` | A saved note and its target. | `SourceRange` |
| `Annotation` | A versioned note and its target’s current review status. | `Content` |
| `List` | Matching annotations in source order. | `Annotation` |
| `ranking::Record` | Searchable text with result metadata. | — |
| `Encoder` | A mapping from texts to vectors. | — |
| `ranking::Query` | A search phrase with optional semantic ranking. | `Encoder` |
| `ranking::corpus::Hit` | A passage with result metadata. | — |
| `ranking::Matches` | Ranked passages and their ranking mode. | `ranking::corpus::Hit` |
| `embedding::Knowledge` | Searchable catalog entries, documents and annotations grouped by text digest. | — |
| `embedding::Member` | A scored text with all its origins. | — |
| `embedding::Point` | One distinct text, its vector and its current cluster. | `embedding::Member` |
| `embedding::Link` | A similarity between two cluster centers. | — |
| `embedding::Cluster` | A semantic group of distinct texts. | `embedding::Member`, `embedding::Link` |
| `logs::Entry` | A public event with workflow context. | — |
| `logs::Page` | Matching events with an optional cursor. | `logs::Entry` |
| `ui::Address` | A project server’s loopback address and process ID. | — |
| `ui::Lease` | Exclusive ownership of the project UI. | — |
| `ui::Instance` | An existing server or permission to start one. | `ui::Address`, `ui::Lease` |
