---
template: process
directory: '.'
dependencies:
  files:
  - .stopslop/stopslop.spec
  - apps/stopslop/src/cli/search.rs
  - domain/indexing/crates/graph/Cargo.toml
  - domain/indexing/crates/graph/src/linking.rs
  - domain/indexing/crates/index/Cargo.toml
  - domain/indexing/crates/index/src/embedding.rs
  - domain/indexing/crates/index/src/index.rs
  - domain/indexing/crates/index/src/navigation.rs
  - domain/indexing/crates/index/src/search.rs
  - domain/indexing/crates/index/src/search/status.rs
  - domain/indexing/crates/index/src/watcher.rs
  - domain/indexing/crates/store/Cargo.toml
  - domain/indexing/crates/store/src/annotations.rs
  - domain/indexing/crates/store/src/docs.rs
  - domain/indexing/crates/store/src/docs/catalog.rs
  - domain/indexing/crates/store/src/logs/capture.rs
  - domain/indexing/crates/store/src/logs/entry.rs
  - domain/indexing/crates/store/src/logs/query.rs
  - domain/indexing/crates/store/src/logs/writer.rs
reviewed:
  .stopslop/stopslop.spec: 70995cf826a53ec7
  apps/stopslop/src/cli/search.rs: 645d7af363cee7ce
  domain/indexing/crates/graph/Cargo.toml: 2eeca92a8efecc4e
  domain/indexing/crates/graph/src/linking.rs: 0a1a3bb26fa294b0
  domain/indexing/crates/index/Cargo.toml: f3032b63896c3063
  domain/indexing/crates/index/src/embedding.rs: 0690355dc88c8f3a
  domain/indexing/crates/index/src/index.rs: 327e2ae025332bf2
  domain/indexing/crates/index/src/navigation.rs: 1bfed5a007353d35
  domain/indexing/crates/index/src/search.rs: b98aff9ab75a6153
  domain/indexing/crates/index/src/search/status.rs: 02c5a759b2202533
  domain/indexing/crates/index/src/watcher.rs: edde5ba263f44164
  domain/indexing/crates/store/Cargo.toml: 8a471c742ef4deb7
  domain/indexing/crates/store/src/annotations.rs: c1b64ca9531bb24b
  domain/indexing/crates/store/src/docs.rs: 8fea2e1e4a4b0cb5
  domain/indexing/crates/store/src/docs/catalog.rs: bc8a0213e6a77e97
  domain/indexing/crates/store/src/logs/capture.rs: 90a58fc656eeab68
  domain/indexing/crates/store/src/logs/entry.rs: 25787b37efb0576c
  domain/indexing/crates/store/src/logs/query.rs: aaf3df82abb6dbe3
  domain/indexing/crates/store/src/logs/writer.rs: f002fccdf62ab92e
---
# Where is a name defined and who uses it?

## Steps

Index the parsed project, resolve references using the available evidence and let the caller inspect the selected declaration. Search can suggest candidates before a precise match is known.

### Packages

| Package | Responsibility |
| --- | --- |
| `graph` | Resolve cross-file uses of declarations, imports and members. |
| `index` | Refresh searchable code and answer navigation requests. |
| `store` | Persist rebuildable indexes and logs, and read versioned project resources. |

### Behavior

| Operation | Implementation | Result and limits |
| --- | --- | --- |
| Refresh the index | `index` | Publish the latest searchable project facts. Only the current generation should be visible. A conflicting update must not publish stale results. |
| Resolve references | `graph` | Link uses to declarations where enough evidence exists. Unresolved uses remain visible as uncertain. |
| Find code | `index` | Find named declarations or relevant code and inspect their locations. |
| Trace a change | `index` | Inspect callers, dependencies and potentially affected tests before editing. |
| Watch the project | `index` | Wait for relevant file changes and refresh the searchable state. |
| Fetch the embedding model | `index` | Fetch the model needed for local semantic ranking. |
| Group search results | `stopslop (Cargo)` | Group indexed vectors and return representative sources. |
| Read annotations | `store` | Find review feedback by scope or by its relationship to a run. |
| Save an annotation | `store` | Attach feedback to a file, declaration or line range. The selected source must still match the reviewed revision. |
| Remove an annotation | `store` | Delete the identified note at the expected revision. |
| Read documents | `store` | Return a project document and the state of its links. |
| Search documents | `store` | Rank the project documents relevant to a question. |
| Save a document | `store` | Store reviewed Markdown and refresh the evidence it tracks. |
| Append to a document | `store` | Add a contribution to an existing current document. Stale documents need review before appending. |
| Search annotations | `store` | Find notes whose text or source matches a question. |
| Read templates | `store` | List document formats or inspect one template. |
| Maintain templates | `store` | Create, replace or remove a project template subject to its usage constraints. |
| Inspect activity | `store` | Return a bounded page of matching log entries. |
| Record activity | `store` | Retain project activity and structured fields. Log delivery is best effort. Logging failure must leave the original result intact. |
| Preview an annotation target | `store` | Locate a file, declaration or folder before writing the first note. |
| Inspect the index | `index` | Report which project is indexed and how much it covers. |
| Query the local index | `index` | Inspect indexed code through the command line, including declaration matches and callers. |
| Collect project events | `store` | Collect fields under a project span and offer the entry to a bounded queue. Only public event targets are eligible. Busy queues can drop events. |
| Flush queued entries | `store` | Group queued entries by project before appending each batch. |
| Initialize code search | `index` | Prepare the searchable code index with the pinned model. |

## Checks

Keep unresolved mentions separate from confirmed references. Searching for the same spelling can find unrelated declarations. Rebuilding local state must preserve the project’s documents and annotations.

For paged navigation, repeat the same request with the returned offset. MCP prints the continuation as `offset=…`. A structured client reads `next`.
