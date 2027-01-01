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
  domain/workflows/crates/workflow/src/catalog.rs: 0a74af440da751c4
  domain/workflows/crates/workflow/src/run.rs: d5cb25406061e8b8
---
# Give a fresh agent the right skills

## What

An owner can put a few essential instructions in every project session while keeping specialist guidance available on demand.

## How

Mark a skill for preload and reconnect MCP. A fixed project sends the selection on connection. A multi-project server sends it on the first ordinary call and when switching projects.

A run freezes its lessons at the start. A project assignment receives assigned and preloaded skills once each. Additional searches read the current catalog in its checkout. Blind and report groups receive only the lessons their tasks name.

## Why

An agent changing an endpoint should know to look for API conventions. A reminder to search `api` and `transport` helps distinguish the service contract from the protocol. An independent designer must be free to question the existing implementation.