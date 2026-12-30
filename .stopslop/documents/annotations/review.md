---
template: use-case
directory: apps/stopslop/vscode
dependencies:
  files:
  - apps/stopslop/vscode/package.json
  - domain/indexing/crates/store/src/annotations.rs
reviewed:
  apps/stopslop/vscode/package.json: bb5c9b1acd5d1433
  domain/indexing/crates/store/src/annotations.rs: c1b64ca9531bb24b
---
# Pass source feedback to an agent

## What

A reviewer can flag one decision in code and have a fresh agent revisit the right place.

## How

The reviewer adds an annotation to a line range, file or directory. The agent reads the annotation. Stopslop compares the target with the reviewed source. If the source changed, the agent rereads the target. For a current target the agent checks the requirement. If the feedback could retire behavior, the agent asks the owner for a decision. Otherwise the agent proposes a change.

## Why

A stale line number can point at a different operation. A removal note starts a conversation about the behavior the owner still needs.