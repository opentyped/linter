---
template: requirements
directory: domain/parsing/crates/lang
dependencies:
  directories:
  - domain/parsing/crates/lang
reviewed:
  domain/parsing/crates/lang: 41f5c46ee6af6f9d
---
# Reading a language definition and file

## What it is given

TOML, a grammar loader keyed by location and digest, shared WebAssembly engine, filename and text.

## What it gives back

Before loading, expose selection, lookup, packaging and coverage rules. List grammars then the package reader, preserving locations, order and duplicates.

Return one file’s declarations, syntax, unresolved links, namespaces, locals, exports, test modules, comments and optional error line.

## Rules

**Definitions and coverage**

Reject invalid TOML and empty separators. Require 64 hex digits per SHA-256, either case. Package reader digests are optional. Default family to language name and member separator to path separator.

Compile shared patterns before dialect additions. Each dialect must capture all non-file kinds and shapes outside `without`. Flag partial coverage. Reject unknown or captured exclusions and unknown captures unless private (`_` prefix). Identify language and module on dialect errors.

Use the first grammar matching the final extension. Reject unsupported files and abandoned parses. Outside recovery, reject `@arguments` that leave no name. Cite language, pattern and byte offsets. Report the first innermost syntax error line, otherwise the earliest `@broken` without a private capture.

**Declarations and code**

Use one-based lines and zero-based, end-exclusive byte ranges. Declaration zero spans the file and takes its stem. Empty files count one line. A final newline adds none.

Nest by closest enclosure, widest first at equal starts. `@rest` extends spans. Last pattern wins for identical endpoints on one node. `@not` retracts earlier kinds, shapes and declaration properties.

Apply facts once to `@of` or the enclosing declaration. Annotations may cross attributes but stop at statements. Include adjacent standalone comments in declaration leads. Last visibility wins, defaulting to private. Exports publish local bindings even under aliases.

When enabled, join consecutive sibling functions, methods or macros of equal kind, name and arity. Keep the first clause’s parameters and all attributes. Split grouped parameters and skip nested signatures. Separate Rust receivers from parameters and preserve generic targets even on empty implementations.

Keep all conditional branches and group `else if` arms under their branch. Propagate test status to nested code and imports. Deduct each test line once per production ancestor. Renumber declaration IDs across files. Keep spans and piece indices local.

**Names and scope**

Ignore comments without shifting offsets. Exclude bindings and imports from references. Prefer wider paths, then `Role` order. Return references in byte order. Identify calls by span. In `send(work, work())` only the second `work` is called.

Allow disjoint scopes for type and value locals. Start lookup outside the declaration for implemented types and file-module return types.

Expand grouped imports in capture order, preserving original selections, aliases, wildcard exclusions and explicit scope. Grouped `self` denotes its prefix.

Standalone comments cover the following statement or declaration across attributes. Trailing or untargeted comments cover only their starting line.

## No requirements

Callers fetch and verify modules, select files and tests, resolve cross-file names and interpret suppressions.
