---
template: use-case
directory: domain/knowledge
dependencies:
  files:
  - domain/knowledge/crates/knowledge/src/files.rs
  - domain/knowledge/crates/knowledge/src/manage.rs
reviewed:
  domain/knowledge/crates/knowledge/src/files.rs: acf1cd622dad7cff
  domain/knowledge/crates/knowledge/src/manage.rs: 860d964a91230932
---
# Try a different design safely

## What

An owner can explore an alternative while keeping a known version of the design.

## How

The owner saves a named revision. Stopslop compresses the graph into a snapshot. The owner copies the graph and edits the copy independently. To restore a snapshot, Stopslop compares the reviewed versions with both files. If either changed, Stopslop refuses the restore. Otherwise Stopslop replaces the working graph with the snapshot.

## Why

A decision can depend on a flow, a note and a code link together. Restoring them together keeps the design understandable. Earlier versions still need checking against current sources.