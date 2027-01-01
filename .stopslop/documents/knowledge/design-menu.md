---
template: use-case
directory: '.'
dependencies:
  files:
  - apps/stopslop/ui/src/_components/design/knowledge.ts
  - apps/stopslop/ui/src/_components/design/ontology.tsx
  - apps/stopslop/ui/src/_components/design/selection.ts
  - apps/stopslop/ui/src/_components/design/tabs.tsx
  - apps/stopslop/ui/src/api/routes.ts
  - apps/stopslop/ui/src/layout.tsx
  - apps/stopslop/ui/src/pages/design/scope.tsx
  - apps/stopslop/ui/src/pages/flows/navigation.tsx
  - apps/stopslop/ui/src/pages/flows/page.tsx
  - apps/stopslop/ui/src/pages/flows/step.tsx
  - apps/stopslop/ui/src/pages/ontology/page.tsx
  - apps/stopslop/ui/src/root.tsx
reviewed:
  apps/stopslop/ui/src/_components/design/knowledge.ts: 6a6a5f70af1eca40
  apps/stopslop/ui/src/_components/design/ontology.tsx: 625a55d44ac677d8
  apps/stopslop/ui/src/_components/design/selection.ts: 6d78dab4e656bef4
  apps/stopslop/ui/src/_components/design/tabs.tsx: 8795f55d4365064f
  apps/stopslop/ui/src/api/routes.ts: a1b8447266079096
  apps/stopslop/ui/src/layout.tsx: 2c906455c7c02594
  apps/stopslop/ui/src/pages/design/scope.tsx: 513c7358136787fb
  apps/stopslop/ui/src/pages/flows/navigation.tsx: 6d31a65e26dcc1a3
  apps/stopslop/ui/src/pages/flows/page.tsx: 2595d79e09410335
  apps/stopslop/ui/src/pages/flows/step.tsx: 8e6403f668cc2c80
  apps/stopslop/ui/src/pages/ontology/page.tsx: 93d1820bcd311acc
  apps/stopslop/ui/src/root.tsx: 0cdae3ffad4911b3
---
# Follow a design from vocabulary to behavior

## What

In Design, Ontology defines the vocabulary. Knowledge graph shows what holds in one case. Flow shows what happens next.

## How

Open Database in Ontology. Select Table, then compare the fields of “Table references Table” with “Table matches Table”.

Open Knowledge graph. Each tab is one graph. Choose a table to see its keys and SQL. Select a line for its evidence. Drag to pan, scroll or pinch to zoom, and use Fit to see the whole graph. With the diagram focused, use the arrow keys to pan and 0 to fit.

When a flow uses the graph, open it and try a scenario. Select a step to see its inputs, branch and code. Follow the node back to the exact graph and entity.

## Why

A developer can trace a deletion from the question the owner asked to the affected tables and the code to check.