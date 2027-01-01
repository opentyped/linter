---
template: use-case
directory: domain/indexing/crates/store
dependencies:
  files:
  - domain/indexing/crates/store/src/docs/evidence.rs
  - domain/indexing/crates/store/src/docs/reviewed.rs
reviewed:
  domain/indexing/crates/store/src/docs/evidence.rs: 3938b7d4e6e3baaf
  domain/indexing/crates/store/src/docs/reviewed.rs: 49075ebc8dd49ed3
---
# Keeping a decision current

## What

A maintainer can see which documents need revision after a code change.

## How

Link the files and directories that support the claim. Each link has one 16-digit review hash. For a directory it covers the sorted paths and contents of all Git-visible files beneath it. Renames, edits, additions and deletions flag the directory once. A document cannot track itself.

A scan reads a shared folder once. Each document keeps its own review hash. A mismatch flags that document for review. The maintainer reviews the changed source and revises the claim. If another writer saved first, Stopslop rejects the outdated revision. Otherwise Stopslop saves the reviewed document. A stale document rejects an append or a whitespace-only edit.

## Why

Readers of the document and its cited decisions need to know which version the reviewer checked.
