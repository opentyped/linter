---
template: requirements
directory: packages/path
dependencies:
  directories:
    - packages/path
reviewed:
  packages/path: c94b6fa72970dda7
---
# Repository paths and globs

## What it is given

Repository-relative paths and patterns using `/`. `""` denotes root.

## What it gives back

Parent, optional suffix or whole-path `Glob` preserving its spelling. Parse errors explain invalid patterns.

## Rules

- The root and its direct children have parent `""`.
- For root, `below` returns the entire path, even `""`. Otherwise strip the exact `directory/` prefix or return `None`.
- `*` never crosses `/`. `**/` matches zero or more directories. Support `?`, character classes and brace alternatives.

## No requirements

Callers handle disk access, host-path conversion and filesystem containment.