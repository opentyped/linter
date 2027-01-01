---
template: requirements
directory: domain/parsing/crates/source
dependencies:
  directories:
  - domain/parsing/crates/source
reviewed:
  domain/parsing/crates/source: bec47ce9f7c5a6ed
---
# Selecting and reading project files

## What it is given

Starting directory, Git status, disk contents, language definitions, module cache, runtime and optional exclusions and tests.

## What it gives back

Roots, relative paths, bytes, text or excerpts. Full reads return files in selection order with test status, syntax, languages, packages and exclusions. Revisions hash original bytes with SHA-256.

## Rules

**Roots and listings**

Resolve directory links. Search upwards for the nearest match through the checkout top or filesystem root. Repository lookup requires a checkout and defaults to its top. Distinguish missing, broken and bare repositories.

Resolve caller-relative or absolute paths lexically. After reducing `.` and `..`, reject invalid UTF-8 and paths outside the project. Root maps to `""`.

List tracked files even if ignored, plus the untracked files Git would add. Identify the untracked subset. Sort unique relative UTF-8 paths. Exclude submodules. Show nested repositories once as `inner/` and directory symlinks as files. Report deleted paths separately so a document lookup can still find the affected folder.

Report the worktree index, shared `info/exclude` and ancestor `.gitignore` paths from the project’s parent through checkout top, even if absent.

**Selection**

Fingerprint embedded definitions with file boundaries. Return original TOML by exact digest. Include active unpinned local readers in freshness checks.

Previews skip installed files just as full reads do, without loading modules. A project check can instead refuse to run and list the installations it found.

Use every matching language’s markers. Match a directory name, `name/file` or `*/file`. A lone `*` is literal. Check disk even for ignored markers. Adding `env/pyvenv.cfg` hides `env/fee.py` from the next Python preview. Removing the marker restores it.

Keep file order, spelling and duplicates. Only custom selection lists nested repositories as exclusions. Report installations in path order, counting file occurrences and skipping directories covered by earlier rows.

Use the first language matching the final extension. Flag duplicate language names at the second definition. Resolve modules beside definitions. A nested Git worktree may read a missing relative WASM build from its containing checkout of the same repository. Both must ignore the untracked path. Verify any declared digest. Require SHA-256 for grammars and remote readers. Distinguish module, grammar initialization and reader errors by language.

Honor caller tests. Apply globs from the nearest directory with a selected manifest of any active language, otherwise the root. A single `*` cannot cross `/`.

`Languages::offline` checks built-in language definitions once in their original order. Parse one text at a time with pinned local grammars. Skip package readers. An unknown extension returns `None` before loading a grammar. A missing grammar fails the lookup without a download.

**Reading**

Follow `io/requirements` for rooted reads. Refused sources yield line-zero errors without language or revision. Refused required manifests abort reads. Unrecognized files have empty units except for a manifest’s file declaration.

Whole-file text requires valid UTF-8. Replace invalid sequences for parsing and excerpts. Clip inclusive excerpts to available lines. Separate one-based line numbers from text with tabs. Empty excerpts have no range.

Keep units with recovered errors. Read failures and abandoned parses abort the batch. Report the first failing path in input order without revealing link targets.

## No requirements

Callers keep non-Unix trees stable during reads. Reversed ranges and parser reuse are unspecified.
