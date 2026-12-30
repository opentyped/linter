---
template: use-case
directory: domain/indexing/crates/index
dependencies:
  files:
  - domain/indexing/crates/index/src/navigation.rs
  - domain/indexing/crates/index/src/navigation/impact.rs
reviewed:
  domain/indexing/crates/index/src/navigation.rs: 21cde46e07bd53a0
  domain/indexing/crates/index/src/navigation/impact.rs: f6d83187312f0941
---
# Trace the effect of a change

## What

Before editing a function, find its callers and affected tests.

## How

Select the declaration or a line in its file. Follow confirmed callers to the requested depth. Tests can surface beyond that depth. Inspect possible name matches separately.

## Why

A changed signature can break a distant caller. Two methods with the same name can be unrelated.
