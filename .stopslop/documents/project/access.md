---
template: use-case
directory: '.'
dependencies:
  files:
  - apps/mcp/src/server.rs
  - apps/stopslop/src/main.rs
  - apps/stopslop/ui/src/pages/issues/page.tsx
  - apps/stopslop/vscode/package.json
reviewed:
  apps/mcp/src/server.rs: addd45e8eba5450a
  apps/stopslop/src/main.rs: 8f0fde261bdb5e5f
  apps/stopslop/ui/src/pages/issues/page.tsx: bd9c0ac6b31c1514
  apps/stopslop/vscode/package.json: bb5c9b1acd5d1433
---
# Choose where to work

## What

A developer can work on one project from the editor, terminal, browser or an agent session.

## How

In VS Code the reviewer selects a range and writes an annotation. In the terminal the developer runs a check. In the browser the maintainer inspects a finding and opens the source. The agent reads the annotation through MCP and follows its file and line to the code. Each MCP tool returns a single text reply. For example, `arch_overview` shows file rules first and accepts `details=true` for global rules. Only an unassigned MCP server can open the UI. The owner reviews the proposed change.

## Why

A reviewer can leave feedback next to code and discuss it later with a new agent. Both can see the same decision.