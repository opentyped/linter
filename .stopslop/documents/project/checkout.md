---
template: use-case
directory: '.'
dependencies:
  files:
  - domain/indexing/crates/store/src/resources.rs
  - schema.sql
reviewed:
  domain/indexing/crates/store/src/resources.rs: 9c2779121de81666
  schema.sql: e399f0eac1267fdf
---
# Hand the project to a fresh agent

## What

A maintainer can give another developer the project decisions without copying a private working directory.

## How

Git carries the accepted project knowledge. The developer opens a checkout. Stopslop reads project documents and the knowledge graph from files. The developer requests a code search. Stopslop checks the index fingerprint. With a matching index, the search uses that index. With no index or a changed fingerprint, Stopslop rebuilds the code index before the search uses it. The local database holds the code index.

## Why

Project decisions must survive a change of machine. Rebuilding the index restores navigation. Discarding the local database loses runs, recorded instructions and logs. Finish or cancel active assignments before discarding local state.