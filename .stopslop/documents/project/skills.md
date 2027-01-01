---
template: use-case
directory: '.'
dependencies:
  files:
  - apps/mcp/src/preload.rs
  - domain/workflows/crates/toolbox/src/search.rs
  - domain/workflows/crates/workflow/src/catalog.rs
  - domain/workflows/workflow/skills/process/guidance.yml
reviewed:
  apps/mcp/src/preload.rs: b3ec26fb3906971e
  domain/workflows/crates/toolbox/src/search.rs: c0b07412e0182d7a
  domain/workflows/crates/workflow/src/catalog.rs: 0a74af440da751c4
  domain/workflows/workflow/skills/process/guidance.yml: c7315cbd39a7df5c
---
# Find the convention before changing code

## What

An agent can discover how the project handles a change even if the request uses different words.

## How

Start each task with the assigned lessons. With project access, describe the outcome and a failure in a catalog search. Try “save an order and queue a job together”. Choose `database` or `workers` from the fixed domains. Use a tag alone to browse all matching skills. Put narrower terms such as “row lock” in the query. Open the relevant skills and read their examples. If the local model is unavailable, try concrete words and tags. Repeat when the work changes.

## Why

An endpoint request can involve service boundaries, error handling and generated clients. Search the responsibilities behind the route as well as its name.