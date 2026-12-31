---
template: use-case
directory: '.'
---
# Why is an outside caller still visible?

## What

Use place to preview a proposed path. Inspect actual links to find consumers.

## How

A unit groups production files and occupies a rank. Within a level, dependencies rank below consumers. Independent units can share a rank. Resolved runtime calls affect rank but never add to import counts.

## Why

The dependencies command uses scoped inspection. Code::sites numbers non-test uses from zero per file before filtering, including imports. A grouped finding can retain several positions. Each identifies one use with possibly several targets. Any target under the selection qualifies. An outside finding with missing evidence puts its rule in untraced. An empty evidence list means the finding is local.