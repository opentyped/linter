---
template: requirements
directory: domain/indexing/crates/index
dependencies:
  directories:
  - domain/indexing/crates/index
reviewed:
  domain/indexing/crates/index: f0b23c0f4bf5389f
---
# Code search and navigation

## What it is given

Supply a Git checkout directory, cache and request. Resolve CLI paths from the caller and navigation targets from the project root. Watchers take a listener.

## What it gives back

- Search returns text or JSON. `find` matches names case-insensitively with `*` wildcards. It defaults to 30. `about`, `like` and `explore` default to 12. Reject zero limits.
- `explore` reports `not_found` on a miss. List files by first displayed match and declarations in source order.
- A parent under 60 lines covers matching members. At 60 lines or more, prefer matching members when present. Count uses for displayed matches only. Keep links to covered members.
- Allow 24,000 characters of numbered source in rank order. If a body does not fit, mark it `cut` and try the next one.
- `show` includes callers, callees and current notes. On a lookup miss, try the exact indexed file or line. If two declarations match, offer the choices. A directory cannot stand in for a file.
- Separate confirmed uses and affected tests from name matches. Count distinct lines per caller. If `pay` starts on line 7 and calls `save` on line 8, `at` points to 8 and `target` to 7. Report dependents by shortest distance.
- Navigation groups reusable targets by path. Resume with `next` as `offset` and keep the original targets and filters. Offer distinct choices on ambiguity.

## Rules

Preserve the distinction between resolved consumers and possible matches. A compact view can defer name matches and nearby declarations if callers can resume at the first omitted item using the original targets and depth.

**Navigation**

- Apply `within` before limiting `code_search` to 1–100 results (default 20). Prefer exact paths and qualified names. For `fees.txt`, rank `fees.txt` before `notes/fees.txt` and exclude `old-fees.txt` when either precise match exists. Omit semantic suggestions for explicit selectors. On direct misses, scan indexed text unless a recognized question word precedes a space. Flag incomplete scans.
- Accept 1–25 nonblank targets. `code_outline` resolves ownership before filtering. `code_expand` follows resolved dependencies 0–3 levels. `code_impact` follows confirmed users 1–10 levels (default three) and includes affected tests.
- For indexed expansion and impact, only a lookup miss permits fallback. If several declarations start on the requested line, choose a returned selector. If none starts there, prefer an enclosing declaration, then a literal line in the exact indexed file. Both operations reject line zero and lines past the end of the file.

**Source and notes**

- `context` requires one-based `path:line`, depth zero and 0–30 lines per side. Validate first-party membership. Skip indexing, model loading and storage creation. Reject missing lines even when neighbors exist.
- Bound expansion to 2 MiB per file and 16 MiB total. Preserve the whole-file SHA-256 across chunks. Preview current notes on overlapping lines, files and ancestor directories on the first chunk only.

**Storage and freshness**

Use the nearest `.stopslop/` within the Git boundary. Marked projects and initialization use `.stopslop/local/stopslop.db`. Otherwise cache by Git root. Exclude `.stopslop/local/` recursively. Only `stopslop search init` fetches the model. Until then, search matches text.

`Navigator` refreshes before graph requests. Recheck database identity, file membership, metadata, readers, languages, indexer version and model availability. Lock rebuilds and verify inputs again after reading. Retry once, then return `aborted` without publication if inputs keep changing.

Subscribe before opening the initial snapshot. Call the listener only after a later refresh publishes changes. A listener can stop the watch by returning false. Retry an aborted refresh even if no more edits arrive. Return a listener error immediately. Ignore routine database writes. Reopen the index when the database file or its parent directory is replaced. If registration fails and the project still exists, keep any queued edit and poll every two seconds.

## No requirements

Callers refresh retained indexes before direct queries and manage knowledge refresh separately.
