---
template: use-case
directory: '.'
dependencies:
  files:
  - apps/mcp/src/preload.rs
  - domain/workflows/crates/workflow/src/catalog.rs
  - domain/workflows/crates/workflow/src/run.rs
reviewed:
  apps/mcp/src/preload.rs: b3ec26fb3906971e
  domain/workflows/crates/workflow/src/catalog.rs: e35c8611cccc82cc
  domain/workflows/crates/workflow/src/run.rs: d5cb25406061e8b8
---
# Give a fresh agent the right skills

## What

An owner can put a few essential instructions in every project session while keeping specialist guidance available on demand.

## How

The owner marks a skill for preload. A fixed project sends the selected skills when MCP connects. A multi-project server sends project skills on the first ordinary tool call and when switching projects. An assignment always uses its frozen brief. A workflow freezes the skill selection at the start. A project assignment receives the assigned and preloaded skills once each. A blind or report assignment receives only its assigned skills.

## Why

An agent changing an endpoint should know to look for API conventions. A short reminder to search lets the agent find the right convention on demand. An independent designer must be free to question the existing implementation.