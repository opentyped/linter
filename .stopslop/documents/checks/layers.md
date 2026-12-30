---
template: use-case
directory: domain/linting
dependencies:
  files:
  - .stopslop/stopslop.spec
  - domain/linting/crates/arch/src/checks.rs
reviewed:
  .stopslop/stopslop.spec: d7273e91f361c7a3
  domain/linting/crates/arch/src/checks.rs: 39866dca709737ee
---
# Follow a dependency through the layers

## What

A maintainer can see what depends on a package before changing it.

## How

The map groups production files by their declared level or layer. It places dependencies below consumers within a level. Members of a cycle share a rank. The maintainer selects a unit and inspects the actual links. If a link crosses a forbidden boundary, the maintainer opens the finding and follows it to source.

## Why

Permission to use another layer does not prove a dependency exists. An actual link shows the cost of changing or removing the package.