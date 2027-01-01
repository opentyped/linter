---
template: use-case
directory: '.'
dependencies:
  files:
  - apps/mcp/src/guide.rs
  - apps/mcp/src/guide.txt
  - domain/workflows/crates/workflow/src/brief.rs
  - domain/workflows/crates/workflow/src/catalog.rs
  - domain/workflows/crates/workflow/src/run/frozen.rs
reviewed:
  apps/mcp/src/guide.rs: 94c125cfbcc5b33b
  apps/mcp/src/guide.txt: 987b5c427e4ab889
  domain/workflows/crates/workflow/src/brief.rs: a2d7d2334b746cc1
  domain/workflows/crates/workflow/src/catalog.rs: 719ab653997f032d
  domain/workflows/crates/workflow/src/run/frozen.rs: 7a4f10b98ac74b5f
---
# Give a fresh agent the right skills

## What

An owner can give every project assignment the same starting instructions and keep specialist guidance available on demand.

## How

A lead reads `preload/main` on connection. In **Skills**, mark **Preload** before the run freezes its catalog.

Edit a preloaded lesson mid-run. Claim the next task and check for the frozen text. Project assignments show preloaded skills inline. For a listed skill, call `workflow_brief` with the assignment and skill ID. Search the current catalog for additional guidance. Blind and report groups receive only the lessons their tasks name.

## Why

An agent changing an endpoint should know to look for API conventions. A reminder to search `api` and `transport` helps distinguish the service contract from the protocol. An independent designer must be free to question the existing implementation.