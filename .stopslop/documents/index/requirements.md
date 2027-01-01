---
template: requirements
directory: domain/indexing/crates/index
dependencies:
  directories:
  - domain/indexing/crates/index
reviewed:
  domain/indexing/crates/index: a7be57bd1925b372
---
# Code search and navigation

## What it is given

Supply a Git checkout directory, cache and request. Resolve CLI paths from the caller and navigation targets from the project root. Watchers take a listener.

## What it gives back

- Search returns text or JSON. `find` matches names case-insensitively with `*` wildcards. It defaults to 30. `about`, `like` and `explore` default to 12. Reject zero limits.
- `explore` reports `not_found` on a miss. List files by first displayed match and declarations in source order.
- A parent under 60 lines covers matching members. At 60 lines or more, prefer matching members when present. Count uses for displayed matches only. Keep links to covered members.
- Allow 24,000 characters of numbered source in rank order. If a body does not fit, mark it `cut` and try the next one.
- `show` includes callers, callees and current notes. Only a lookup miss permits indexed file or exact-line fallback.
- Separate confirmed uses and affected tests from name matches. Count distinct lines per caller. If `pay` starts on line 7 and calls `save` on line 8, `at` points to 8 and `target` to 7. Report dependents by shortest distance.
- Navigation groups reusable targets by path. Resume with `next` as `offset` and keep the original targets and filters. Offer distinct choices on ambiguity.

## Rules

**Navigation**

- Apply `within` before limiting `code_search` to 1–100 results (default 20). Prefer exact paths and qualified names. Omit semantic suggestions for explicit selectors. On direct misses, scan indexed text unless a recognized question word precedes a space. Flag incomplete scans.
- Accept 1–25 nonblank targets. `code_outline` resolves ownership before filtering. `code_expand` follows resolved dependencies 0–3 levels. `code_impact` follows confirmed users 1–10 levels (default three) and includes affected tests.

**Source and notes**

- `context` requires one-based `path:line`, depth zero and 0–30 lines per side. Validate first-party membership. Skip indexing, model loading and storage creation. Reject missing lines even when neighbors exist.
- Bound expansion to 2 MiB per file and 16 MiB total. Preserve the whole-file SHA-256 across chunks. Preview current notes on overlapping lines, files and ancestor directories on the first chunk only.

**Storage and freshness**

Use the nearest `.stopslop/` within the Git boundary. Marked projects and initialization use `.stopslop/local/stopslop.db`. Otherwise cache by Git root. Exclude `.stopslop/local/` recursively. Only `stopslop search init` fetches the model. Until then, search matches text.

`Navigator` refreshes before graph requests. Recheck database identity, file membership, metadata, readers, languages, indexer version and model availability. Lock rebuilds and verify inputs again after reading. Retry once, then return `aborted` without publication if inputs keep changing.

Watch before refreshing. Batch changes, retry aborted refreshes and notify after publication. Ignore routine database writes. Reopen the index when the database file or its parent directory is replaced. Poll every two seconds if native watching fails.

## No requirements

Callers refresh retained indexes before direct queries and manage knowledge refresh separately.
