---
template: requirements
directory: domain/linting/crates/command
dependencies:
  files:
  - apps/stopslop/src/cli.rs
  - apps/stopslop/src/cli/render.rs
  - apps/stopslop/src/main.rs
  - domain/workflows/crates/toolbox/src/architecture.rs
  directories:
  - domain/linting/crates/command
reviewed:
  apps/stopslop/src/cli.rs: 1add20bc81abe1be
  apps/stopslop/src/cli/render.rs: e3573c5a53995c97
  apps/stopslop/src/main.rs: 8f0fde261bdb5e5f
  domain/linting/crates/command: 7c4d6fbb2e8faeae
  domain/workflows/crates/toolbox/src/architecture.rs: a3ae60203a4cff7b
---
# Using Stopslop architecture commands

## What it is given

Supply a `Command`, starting directory and module cache. Keep paths inside the project. `check` and `dependencies` need existing paths. `place` accepts proposals.

## What it gives back

Report project-relative paths. Use `--json` to read `check`, `place`, `catalog`, `describe` and `add` as structured values. Other architecture commands return a string in this mode. A reader closing the output pipe early leaves the exit code unchanged. Exit 1 for open `check` findings, 2 for errors and 0 otherwise, including dependency violations.

## Rules

For the same paths, the expanded check lists allowed findings separately and keeps the original totals. The MCP client requests this list with `arch_check(exceptions=true)`. Skipped external checks remain visible.

**Placement and dependencies**

`overview`, `dependencies`, `gaps` and `check` require matching locks. `place` and `describe` accept previous pins. Remote modules require pins.

`overview` shows nesting, patterns, purposes, explicit levels and occupied instances. Include descendants in file and line totals. Group unplaced files by top directory, root first. Count ignored files separately.

`place` uses the first matching language. Show enclosing instances outermost first, effective levels, local and global checks. `ignore` overrides `tests`.

Report production references at the first differing layer or instance. Filtering preserves instance labels and project ranks. Show local ranks inside single-unit selections.

`dependencies` shows direct dependencies, cycles, upward links, permissions and findings for `uses`, `flow`, `cycles` and `connect` without running programs. Separate declaration and file-only counts. Include runtime calls in ranks, exclude them from counts and list their direction, transport and spec line.

For a path show incoming and outgoing pairs with earliest caller lines. Keep violations at callers. Flag missing target evidence by rule and truncation beyond 60 units or file pairs.

**Checks and gaps**

`check` runs project-wide before filtering findings and exceptions to selected paths, ancestors, descendants, root and spec. `--no-run` skips rules with program permissions. Deserialization defaults to `no_run=true`. JSON separates `findings`, `excepted` and `unasked`, preserving document IDs and known file revisions for positive lines.

`gaps` groups unplaced files and files matching no child. Show the outermost directory whose files all share that gap. If only `src/a` and `src/b` are unplaced and `src/c` has a layer, list the first two files separately. Flag missing descriptions, levels, checks, languages, vacant patterns and unresolved or manifest-only imports. Skip ignored files. Exclude spec and lock from placement and language gaps. `--max` defaults to 100 lines per section. Report omissions even at zero.

**Catalog and edits**

`describe` tries project, release, then glossary in request order. Match rule digests before attaching bundled examples. Explain fallbacks. `stopslop.spec` returns the glossary.

`add` declares each catalog entry once. Report unused additions, missing declarations and approval. Refresh only matching locks. `fmt` relocks changed text. `lock` prefers previous pins, then release digests. `--update` refetches all.

`upgrade` requires a matching spec digest and release. Accept `opentyped/linter` for official `opentyped/stopslop` releases. Match filenames before trying `rule-` or `language-`. Report missing assets, preserve unmatched URLs and relock.

## No requirements

People choose upgrades and pin refreshes. Read-only MCP tools skip programs.
