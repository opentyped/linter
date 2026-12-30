---
template: use-case
directory: domain/indexing
dependencies:
  files:
  - domain/indexing/crates/store/src/ranking/vectors.rs
  - domain/indexing/crates/store/src/search/postings.rs
reviewed:
  domain/indexing/crates/store/src/ranking/vectors.rs: 6b0e59e7a30077a1
  domain/indexing/crates/store/src/search/postings.rs: 1bec054a542b6a81
---
# Find code from a question

## What

A developer can find relevant code without knowing a function name.

## How

The developer describes a behavior. Stopslop ranks matching terms. With the local model available, Stopslop combines text and vector rankings. Without the model it uses text alone. The developer opens the matching declaration and checks its callers.

## Why

A maintainer should be able to trace a decision to its implementation on a machine that has never downloaded an embedding model.