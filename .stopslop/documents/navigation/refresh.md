---
template: use-case
directory: domain/indexing
dependencies:
  files:
  - domain/indexing/crates/index/src/index.rs
  - schema.sql
reviewed:
  domain/indexing/crates/index/src/index.rs: 327e2ae025332bf2
  schema.sql: e399f0eac1267fdf
---
# Trust a search after an edit

## What

A developer can rely on the last complete code index while the project changes.

## How

Stopslop reuses the index when the fingerprint matches. Otherwise it reads the project and checks the inputs again. When they are stable, Stopslop publishes the new index without changing run history. If the files change during the read, Stopslop retries once. A second change stops the refresh and preserves the previous index.

## Why

A caller from a different revision could make a removal look safe. The next request can retry once the checkout settles.