---
template: use-case
directory: domain/indexing/crates/index
dependencies:
  files:
  - domain/indexing/crates/index/src/navigation.rs
  - domain/indexing/crates/index/src/navigation/impact.rs
reviewed:
  domain/indexing/crates/index/src/navigation.rs: 1bfed5a007353d35
  domain/indexing/crates/index/src/navigation/impact.rs: f6d83187312f0941
---
# Trace the effect of a change

## What

Before editing a function, find its callers and affected tests.

## How

The developer selects a declaration or a line in its file. Stopslop follows confirmed callers to the requested depth and reports affected tests, even beyond that depth. The developer inspects possible name matches separately. When a matching name refers to another method, it supplies no evidence of a caller.

The search for affected tests starts from the selected file. Exclude an unrelated name match from the callers and still review every reported test. If the result gives an offset, repeat `code_impact` with the same targets and depth at that offset. If no tests appear, review the confirmed callers.

## Why

A changed signature can break a distant caller. Two methods with the same name can be unrelated.
