---
template: requirements
directory: domain/linting/crates/spec
dependencies:
  directories:
  - domain/linting/crates/spec
reviewed:
  domain/linting/crates/spec: f448bc7fcf2130ca
---
# Specification and lock rules

## What it is given

Supply `.stopslop/stopslop.spec` KDL, paths with stem conventions, a layer chain, module or glossary term. Locks take TOML or digests.

## What it gives back

Return syntax with line numbers, interpreted specs, placements, edited KDL, locks or Markdown definitions. List languages before rules and architects separately. Distinguish unplaced files from unknown paths.

## Rules

**Reading and finishing**

Report one-based lines and mark second declarations of duplicates. Reject repeated properties and unused built-in inputs. Accept only unannotated strings, booleans, signed 64-bit integers and finite 64-bit floats.

Keep `language`, `architect`, `rule`, `ignore` and `tests` at root. Reject `model`. Language and architect addresses must be unique within each kind. Rules take a unique name, address and only `run` children granting separate command prefixes per nonblank string.

Root `connect "app.ts" "tool.rs" via="cli"` declares a directed call. Require distinct exact project-relative paths with `/` separators and transport matching `[a-z][a-z0-9_-]{0,31}`. Reject duplicate triples, citing the first line. Explicit `rule "connect"` makes every `connect` a check, including earlier ones.

`ignore` and `except` require root-relative patterns and a nonblank reason. `tests` allows zero patterns. Strip only direct `except` children from check settings. Finishing rejects the first undeclared check by line and name.

**Placement**

Each layer needs patterns and a name unique among siblings. Allow one `describe` with optional level before a nonblank purpose. Inherit the nearest explicit level. Levels ascend through `std`, `external`, `domain`, `entrypoint`.

`*` stays within a component. `**` spans directories. First claiming sibling wins. Try directories shortest first, then shared stem, then filename. Pattern `api` claims stem file `api.rs` but misses plain `api.rs`. Match children against the remainder.

Report the first overlap per file. Evaluate vacancies per pattern across parent instances, including earlier siblings’ matches. Skip children of unoccupied layers.

**Editing and formatting**

Skip duplicate language and rule declarations. Insert after the last declaration of that kind in valid KDL. Place the first rule after languages, otherwise start at the top. Replace addresses simultaneously in valid specs, preserving unrelated bytes.

Group languages, rules with architects, scopes, connections, checks and layers. Keep the file header in place. Move the comments above a directive and after its closing brace with it. Preserve value spelling and order within groups. Indent four spaces. Wrap between entries at 120 bytes. Leave typed, ambiguous or already formatted input unchanged.

**Locks and glossary**

`.stopslop/stopslop.lock` accepts only `spec` and optional `modules`. Require 64 lowercase hexadecimal digits per SHA-256. Keep the first pin per URL and write in URL order. Group allowance terms under `Source comments`.

## No requirements

Callers store files, resolve endpoints, fetch and hash modules, execute checks and report coverage gaps.
