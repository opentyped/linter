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
  - apps/stopslop/ui/src/pages/design/containers
  - apps/stopslop/ui/src/pages/design/schema
reviewed:
  apps/stopslop/ui/src/_components/design/relationships.ts: 43b0594f8c12767c
  apps/stopslop/ui/src/_components/design/tabs.tsx: 8795f55d4365064f
  apps/stopslop/ui/src/pages/design/arrow.tsx: cc4154b23cf260e3
  apps/stopslop/ui/src/pages/design/containers: 74a7d6cea1f56854
  apps/stopslop/ui/src/pages/design/details.tsx: a9787b1a77aad966
  apps/stopslop/ui/src/pages/design/entities.tsx: 2c12ff9c583d3b1b
  apps/stopslop/ui/src/pages/design/layout.ts: 378c2bd5f0deb12f
  apps/stopslop/ui/src/pages/design/network.tsx: 6f7b420b4f29f785
  apps/stopslop/ui/src/pages/design/page.tsx: b4bd3777e072c5ca
  apps/stopslop/ui/src/pages/design/schema: 7b1c53ea24cda299
  apps/stopslop/ui/src/pages/design/scope.tsx: 513c7358136787fb
  domain/knowledge/crates/knowledge/src/view.rs: f11c59c205a42715
  domain/knowledge/crates/ontology/src/graph.rs: e7ffeec121b2cc8b
---
# Read a project without knowing its code

## What

Choose the graph that answers your question. Select a relationship for its evidence or an entity for its source links and notes.

## How

[Code](#/graph?graph=Code) opens on the full graph. Point to an operation to highlight its connections. Select it to see its callers and effects. Choose **Packages** for dependencies grouped by domain. **Full graph** brings all entities back.

In [Database](#/graph?graph=Database), select a table for its keys, constraints, models and SQL. Solid lines mark foreign keys. Dashed lines mark joins. Select a line for its columns.

Use **Containers** to group related entities. An explicit group takes priority over a package’s domain on the card diagram. Removing a container keeps the entities and links.

## Why

You can check which callers and records a change could affect before editing code.