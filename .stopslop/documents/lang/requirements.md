---
template: requirements
directory: domain/parsing/crates/lang
dependencies:
  directories:
  - domain/parsing/crates/lang
reviewed:
  domain/parsing/crates/lang: d20d40f0e0df98bb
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

Use the first grammar matching the final extension. Reject unsupported files and abandoned parses. Outside recovery, reject `@arguments` that leave no name for a required slice. Explicit call names need no slice. Methods and members only count arguments. Cite language, pattern and byte offsets. Report the first innermost syntax error line, otherwise the earliest `@broken` without a private capture.

**Declarations and code**

Use one-based lines and zero-based, end-exclusive byte ranges. Declaration zero spans the file and takes its stem. Empty files count one line. A final newline adds none.

Nest by closest enclosure, widest first at equal starts. `@rest` extends spans. Last pattern wins for identical endpoints on one node. `@not` retracts earlier kinds, shapes and declaration properties.

Apply facts once to `@of` or the enclosing declaration. Annotations may cross attributes but stop at statements. Include adjacent standalone comments in declaration leads. Last visibility wins, defaulting to private. Exports publish local bindings even under aliases.

When enabled, join consecutive sibling functions, methods or macros of equal kind, name and arity. Keep the first signature, append attributes in order and end at the last clause. Children use the merged declaration’s ID. Split grouped parameters and skip nested signatures. Separate Rust receivers from parameters and preserve generic targets even on empty implementations.

Keep all conditional branches and group `else if` arms under their branch.

Read every `@test` marker in a match. If the match names an `@of` target, apply all its markers to that target. Otherwise follow each marker separately. Propagate test status to nested code and imports. Deduct each test line once per production ancestor.

Renumber declaration IDs across files. Keep spans and piece indices local.

**Names and scope**

For imports and references, take the first `@comment` in each match. If the grammar marks it as an extra, replace each byte with a space so offsets stay fixed. In `use rates /* note */ :: pay;`, `note` stays out of the import path. Use the original text for include paths.

Exclude bindings and imports from ordinary references. Also record multi-part paths found in macro tokens. Prefer wider paths, then `Role` order. Sort references by start byte, keeping token paths first on ties.

Use the explicit callee name span when present. Otherwise trim trailing whitespace before the argument boundary. If the prefix is empty or the boundary falls outside the span, keep the full reference and skip the unnamed callee. For equal end bytes, the last captured start wins. References must match both endpoints. Only `Role::Member` may start later, as `run` does in `this.run()`. In `send(work, work ())` only the second `work` is called.

Allow disjoint scopes for type and value locals. Start lookup outside the declaration for implemented types and file-module return types.

Expand grouped imports in capture order, preserving original selections, aliases, wildcard exclusions and explicit scope. Grouped `self` denotes its prefix.

Keep comments in capture order. Ignore a byte order mark at the start of the file. A comment following code covers only its starting line. When `@of` links consecutive comment captures, each leading comment covers the final target. Without an explicit target, use the next named sibling, even a function argument. Skip grammar extras. Skip attributes only within the same enclosing declaration. At the top level, the file is that declaration. With no target, cover only the starting line.

Two comment lines above `#[inline]` and a Rust function each cover the function through its last line. Their ranges start on different lines and leave the next function uncovered.

## No requirements

Callers fetch and verify modules, select files and tests, resolve cross-file names and interpret suppressions.
