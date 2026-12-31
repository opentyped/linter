---
template: use-case
directory: '.'
dependencies:
  files:
  - apps/mcp/src/preload.rs
  - domain/workflows/crates/toolbox/src/search.rs
  - domain/workflows/crates/workflow/src/catalog.rs
reviewed:
  apps/mcp/src/preload.rs: b3ec26fb3906971e
  domain/workflows/crates/toolbox/src/search.rs: aa9b22f7b8179bd7
  domain/workflows/crates/workflow/src/catalog.rs: e35c8611cccc82cc
---
# Find the convention before changing code

## What

An agent can discover how the project handles a change even if the request uses different words.

## How

The agent reads its preloaded guidance. The agent describes the intended behavior and searches the catalog. If a skill matches, the agent reads the skill and its examples. The agent applies the convention to the request. If no skill resolves an important choice, the agent asks the owner.

## Why

An endpoint request can involve service boundaries, error handling and generated clients. Search the responsibilities behind the route as well as its name.