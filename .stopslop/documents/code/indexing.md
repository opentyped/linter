---
template: process
directory: '.'
dependencies:
  files:
  - .stopslop/stopslop.spec
  - apps/mcp/src/reply/code.rs
  - apps/stopslop/src/cli/render.rs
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
  apps/mcp/src/reply/code.rs: 642714d0cfb37c37
  apps/stopslop/src/cli/render.rs: e3573c5a53995c97
  apps/stopslop/src/cli/search.rs: db8d7f7a2ccdb017
  domain/indexing/crates/graph/Cargo.toml: 2eeca92a8efecc4e
  domain/indexing/crates/graph/src/linking.rs: 06f49678b0de9939
  domain/indexing/crates/index/Cargo.toml: f3032b63896c3063
  domain/indexing/crates/index/src/embedding.rs: 0690355dc88c8f3a
  domain/indexing/crates/index/src/index.rs: 327e2ae025332bf2
  domain/indexing/crates/index/src/navigation.rs: ca6588917d2e3485
  domain/indexing/crates/index/src/search.rs: eaa09c81852d7215
  domain/indexing/crates/index/src/search/status.rs: 02c5a759b2202533
  domain/indexing/crates/index/src/watcher.rs: 25e7961d4b438878
  domain/indexing/crates/store/Cargo.toml: 8a471c742ef4deb7
  domain/indexing/crates/store/src/annotations.rs: c1b64ca9531bb24b
  domain/indexing/crates/store/src/docs.rs: 8ee146807e91f928
  domain/indexing/crates/store/src/docs/catalog.rs: 5c95ce8208d0fd84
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
| Watch the project | `index` | Track edits from before the initial snapshot. Notify the listener after a later change is published. |
| Fetch the embedding model | `index` | Fetch the model needed for local semantic ranking. |
| Group search results | `stopslop (Cargo)` | Group indexed vectors. The terminal shows the first member and an excerpt of up to 80 characters per group. Use `--json` for all members. |
| Read annotations | `store` | Find review feedback by scope or by its relationship to a run. |
| Save an annotation | `store` | Attach feedback to a file, declaration or line range. The selected source must still match the reviewed revision. |
| Remove an annotation | `store` | Delete the identified note at the expected revision. |
| Read documents | `store` | Return a project document and the state of its links. |
| Search documents | `store` | Rank the project documents relevant to a question. |
| Save a document | `store` | Store reviewed Markdown and refresh the evidence it tracks. |
| Append to a document | `store` | Add a contribution to an existing current document. Stale documents need review before appending. |
| Search annotations | `store` | Find notes whose text or source matches a question. |
| Read templates | `store` | List the effective templates or compare a project override with its built-in definition. |
| Maintain templates | `store` | Validate a new template before taking the write lock. Check the reviewed revision before replacing or removing a template. |
| Inspect activity | `store` | Return a bounded page of matching log entries. |
| Record activity | `store` | Retain project activity and structured fields. Log delivery is best effort. Logging failure must leave the original result intact. |
| Preview an annotation target | `store` | Locate a file, declaration or folder before writing the first note. |
| Inspect the index | `index` | Report which project is indexed and how much it covers. |
| Query the local index | `index` | Inspect a declaration and its callers. For a plain file, `search show README.md:2` reads line 2 and reports the revision of the whole file. |
| Collect project events | `store` | Collect fields under a project span and offer the entry to a bounded queue. Only public event targets are eligible. Busy queues can drop events. |
| Flush queued entries | `store` | Group queued entries by project before appending each batch. |
| Initialize code search | `index` | Prepare the searchable code index with the pinned model. |

## Checks

Give `code_expand` a method with both an imported caller and an unrelated method of the same name. Follow the returned offset with `details=true`. The imported caller belongs in the first reply. The possible match remains available in the second.

Check each occurrence before counting calls. In Go, `F[int](1)` invokes the generic function. Storing `F[int]` as a callback only refers to it. Expand a search `Candidate` to check its relevance. A `Possible use` matches a name. Inspect the call site before counting a dependency. Rebuilding local state must preserve the project’s documents and annotations.

For paged navigation, repeat the same request with the returned offset. MCP prints the continuation as `offset=…`. A structured client reads `next`.
