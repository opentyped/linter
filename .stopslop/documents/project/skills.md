---
template: use-case
directory: '.'
dependencies:
  files:
  - apps/mcp/src/guide.rs
  - apps/mcp/src/guide.txt
  - domain/workflows/crates/toolbox/src/search.rs
  - domain/workflows/crates/workflow/src/catalog.rs
reviewed:
  apps/mcp/src/guide.rs: 94c125cfbcc5b33b
  apps/mcp/src/guide.txt: 987b5c427e4ab889
  domain/workflows/crates/toolbox/src/search.rs: c0b07412e0182d7a
  domain/workflows/crates/workflow/src/catalog.rs: 84346f813ac7cfbb
---
# Find the convention before changing code

## What

An agent can discover how the project handles a change even if the request uses different words.

## How

Read the task’s frozen lessons first. With project access, pass the outcome or failure to `catalog_search` for additional guidance. Try “save an order and queue a job together”. Choose `database` or `workers` from the fixed domains. Use a tag alone to browse all matching skills. Put narrower terms such as “row lock” in the query. Open the matching ID with `catalog_read(kind="skill", id="storage/jobs")` and read the example. If the local model is unavailable, try concrete words and tags. Repeat when the work changes.

## Why

An endpoint request can involve service boundaries, error handling and generated clients. Search the responsibilities behind the route as well as its name.