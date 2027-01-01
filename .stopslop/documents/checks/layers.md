---
template: use-case
directory: domain/linting
dependencies:
  files:
  - .stopslop/stopslop.spec
  - domain/linting/crates/arch/src/checks.rs
reviewed:
  .stopslop/stopslop.spec: 70995cf826a53ec7
  domain/linting/crates/arch/src/checks.rs: 2d05b5a7bf0881c8
---
# Follow a dependency through the layers

## What

A maintainer can see what depends on a package before changing it.

## How

The map groups production files by their declared level or layer. It places dependencies below consumers within a level. Members of a cycle share a rank. The maintainer selects a unit. Incoming links show which units depend on it. Outgoing links show the other units it uses. If a link crosses a forbidden boundary, the maintainer opens the finding and follows it to source.

## Why

In the UI, follow the links from Knowledge graph and Flow to the shared canvas. The two pages can both use pan and zoom without depending on each other.

Permission to use another layer does not prove a dependency exists. An actual link shows the cost of changing or removing the package.