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
  domain/workflows/crates/workflow/src/brief.rs: 0e576cb71e542fb8
  domain/workflows/crates/workflow/src/catalog.rs: 84346f813ac7cfbb
  domain/workflows/crates/workflow/src/run/frozen.rs: f49094fa8c712cb1
---
# Give a fresh agent the right skills

## What

An owner can give every project assignment the same starting instructions and keep specialist guidance available on demand.

## How

The main agent reads `preload/main`. Each ready group gets one delegate. In **Skills**, mark **Preload** before the run freezes its catalog.

Edit a lesson mid-run. Claim the next project task. Check the original text appears once. For a listed skill, call `workflow_brief` with the assignment and skill ID. Search the current catalog for additional guidance. Blind and report groups receive only the lessons their tasks name.

## Why

An agent changing an endpoint should know to look for API conventions. A reminder to search `api` and `transport` helps distinguish the service contract from the protocol. An independent designer must be free to question the existing implementation.