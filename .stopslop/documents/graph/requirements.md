---
template: requirements
directory: domain/indexing/crates/graph
dependencies:
  directories:
  - domain/indexing/crates/graph
reviewed:
  domain/indexing/crates/graph: 33e1a2c38ba8bf34
---
# Project reference resolution

## What it is given

Supply `source::Code` with files in any order, parsed syntax, languages, test markers, manifests, workspaces, aliases and exclusions. Text and mention queries also need the source root.

## What it gives back

`Graph` indexes files by path and declarations and references in source order. Assign zero-based IDs consistently across input orders and parallel runs. Preserve source revisions, comments and parse failures. Expose signatures, enclosing declarations innermost first, out-of-line members and type links.

References retain the enclosing declaration, line, expanded name, test status, call and import flags, and written name span where available. Distinguish declaration, single-file, multi-file, external package, library and unknown targets. Preserve entry files and outside origins through re-exports.

## Rules

**Modules and packages**

- Record direct manifest dependencies with their code names and package identities. Exclude development and indirect entries. Missing local targets stay unknown.
- For bare paths try local lookup, aliases then packages. Explicit relative paths cannot fall back to packages. Respect workspace visibility and whole-component boundaries. Follow visible re-exports and stop cycles.
- When a scope binds `save`, consider all bindings in that scope before looking outside it. A wildcard import that excludes `save` cannot supply it. Preserve the order of imports when several refer to the same target.
- Prefer the longest module prefix and implementations over declarations. An ambiguous overload retains file evidence. Only a miss permits a shorter value path.

**Calls and types**

- Show fields and enum members in source order under their direct parent. A method declared elsewhere belongs in the type’s member list, outside the signature. Two definitions can start on the same line.

- Preserve repeated uses and the order of calls and includes on a single line. At the same byte, imports precede ordinary references, which precede includes.
- Respect lexical shadowing, visibility and generic arity. Resolve aliases and bases where declared. Require full type matches. Body imports cannot change signature types.
- Link a typed parameter’s method only when one eligible instance method remains. Account for receiver borrows and competing trait methods in Rust. Exclude tests before judging production uniqueness. Distinguish field reads from calls.
- Resolve a Java argument type separately from the method it is passed to. In `pick(new alpha.Option())`, `alpha.Option` can be known even when `pick` is ambiguous.

**Uncertainty and file links**

- `Unresolved` matches production calls by enclosing declaration and source position, consuming each resolved call once. A possible same-language use, broken declaring file or missing language blocks proof of uniqueness.
- `Mention::all` skips comments and identifiers already explained at that position. In `task.task()`, resolving the base leaves the selector eligible. Keep one mention per enclosing declaration and name, preferring calls. Report the first read error in path order.
- `Ties` counts production links between distinct files with known languages. Prefer defining files over entry files. Keep file-only counts separate. Cluster only declaration links, weighting counts by square root. Return reproducible groups largest first, omitting singletons.

## No requirements

Callers handle parsing and persistence. Spec `connect` edges contribute no references or ties. Mentions cannot prove calls.
