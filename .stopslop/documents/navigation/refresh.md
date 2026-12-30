---
template: use-case
directory: domain/indexing
dependencies:
  files:
  - domain/indexing/crates/index/src/navigation.rs
  - schema.sql
reviewed:
  domain/indexing/crates/index/src/navigation.rs: 21cde46e07bd53a0
  schema.sql: 9d746c021438fdce
---
# Trust a search after an edit

## What

A developer can rely on the last complete code index while the project changes.

## How

Stopslop checks the index fingerprint. If the inputs match, the search uses that index. Otherwise Stopslop reads the project files and verifies the inputs again. When they are stable, Stopslop publishes the new index. If they changed during the read, Stopslop retries once. A second change stops the refresh and preserves the previous index.

## Why

A caller from a different revision could make a removal look safe. The next request can retry after the checkout settles.