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
  - apps/stopslop/ui/src/pages/design/highlights.ts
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
  apps/stopslop/ui/src/pages/design/containers: d14a039730253c53
  apps/stopslop/ui/src/pages/design/details.tsx: a9787b1a77aad966
  apps/stopslop/ui/src/pages/design/entities.tsx: 2c12ff9c583d3b1b
  apps/stopslop/ui/src/pages/design/highlights.ts: 12441a86a1608c83
  apps/stopslop/ui/src/pages/design/layout.ts: 378c2bd5f0deb12f
  apps/stopslop/ui/src/pages/design/network.tsx: 48b68b77bddc5cbc
  apps/stopslop/ui/src/pages/design/page.tsx: b4bd3777e072c5ca
  apps/stopslop/ui/src/pages/design/schema: 3599f620a9a1a447
  apps/stopslop/ui/src/pages/design/scope.tsx: 513c7358136787fb
  domain/knowledge/crates/knowledge/src/view.rs: f11c59c205a42715
  domain/knowledge/crates/ontology/src/graph.rs: 946d8c976da4816e
---
# Read a project without knowing its code

## What

Choose the graph that answers your question. Check a permission’s evidence and prerequisites. Select an entity for source links and notes.

## How

[Code](#/graph?graph=Code) opens on the full graph. Hover or tab to an operation to highlight connections. Select it for callers and effects. **Packages** groups dependencies by domain. **Full graph** restores every entity and link.

In [Database](#/graph?graph=Database), select a table for its keys, constraints, models and SQL. Solid lines mark foreign keys. Dashed lines mark joins. Select a line for its columns.

Use **Containers** to group entities. A container overrides package grouping on cards. It never creates a link. Removing it keeps the entities and links.

## Why

You can check which callers and records a change could affect before editing code.