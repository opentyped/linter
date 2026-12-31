---
template: use-case
directory: '.'
dependencies:
  files:
  - apps/stopslop/ui/src/_components/design/relationships.ts
  - apps/stopslop/ui/src/_components/design/tabs.tsx
  - apps/stopslop/ui/src/pages/design/arrow.tsx
  - apps/stopslop/ui/src/pages/design/details.tsx
  - apps/stopslop/ui/src/pages/design/entities.tsx
  - apps/stopslop/ui/src/pages/design/layout.ts
  - apps/stopslop/ui/src/pages/design/network.tsx
  - apps/stopslop/ui/src/pages/design/page.tsx
  - apps/stopslop/ui/src/pages/design/scope.tsx
  - domain/knowledge/crates/knowledge/src/view.rs
  - domain/knowledge/crates/ontology/src/graph.rs
  directories:
  - apps/stopslop/ui/src/pages/design/architecture
  - apps/stopslop/ui/src/pages/design/containers
  - apps/stopslop/ui/src/pages/design/schema
reviewed:
  apps/stopslop/ui/src/_components/design/relationships.ts: a40b1774093670dc
  apps/stopslop/ui/src/_components/design/tabs.tsx: 8795f55d4365064f
  apps/stopslop/ui/src/pages/design/architecture: d9082d613b94a565
  apps/stopslop/ui/src/pages/design/arrow.tsx: cc4154b23cf260e3
  apps/stopslop/ui/src/pages/design/containers: 3596c254d96ac171
  apps/stopslop/ui/src/pages/design/details.tsx: 7d81a385412003b5
  apps/stopslop/ui/src/pages/design/entities.tsx: 2c12ff9c583d3b1b
  apps/stopslop/ui/src/pages/design/layout.ts: 46afae7cf7bb0bff
  apps/stopslop/ui/src/pages/design/network.tsx: 00a65c578c94d4c9
  apps/stopslop/ui/src/pages/design/page.tsx: c154466254e8c791
  apps/stopslop/ui/src/pages/design/schema: 1b0a20a02e8f6a94
  apps/stopslop/ui/src/pages/design/scope.tsx: 513c7358136787fb
  domain/knowledge/crates/knowledge/src/view.rs: f11c59c205a42715
  domain/knowledge/crates/ontology/src/graph.rs: e7ffeec121b2cc8b
---
# Read a project without knowing its code

## What

Choose the graph that answers your question. Select a relationship for its evidence or an entity for its source links and notes.

## How

In [Code](#/graph?graph=Code), choose a group for its work or a package for its callers. Solid arrows point to runtime dependencies. Dashed arrows point to data the group uses. Select an arrow for evidence. Select an operation to trace callers and effects. Use the arrows beside a count for more connections.

In [Database](#/graph?graph=Database), select a table for its keys, constraints, models and SQL. Solid lines mark foreign keys. Dashed lines mark joins. Select a line for its columns.

Use **Containers** to group related entities. Removing a container keeps the entities and links.

## Why

You can check which callers and records a change could affect before editing code.