---
template: requirements
directory: domain/linting/crates/host
dependencies:
  files:
  - domain/linting/rule.wit
  directories:
  - domain/linting/crates/host
reviewed:
  domain/linting/crates/host: 3b3a0dd0f8aab6e0
  domain/linting/rule.wit: 269218b3923e6f7c
---
# Rule execution and exceptions

## What it is given

Supply a repository snapshot with parsed spec, revision, code and package graph, ignored and untracked paths. Select rules, loaded modules, trust and an optional inspection path.

## What it gives back

`describe` reads component documentation without repository access. Reports separate open findings, exceptions and skipped rules. Sort open findings by path then line and remove duplicates.

Map empty paths to `.` and rule-reported spec problems to the check line. Serialize absent spec lines as zero. Keep document IDs even without lines. Attach checked revisions only to positive lines with known bytes, including exceptions.

## Rules

**Execution**

Reject invalid components and incompatible `rule.wit` interfaces at load. Skip checks without files and, without trust, rules with program permissions. Await all checks. Any failure invalidates the run. Report the first in spec order with rule and line. Explicit refusals are invalid input.

Guests receive read-only repository access and forwarded stderr. Authorized programs run on the host. Credit the first matching whole-word command prefix even on failure. Audit permissions across completed checks.

Use `""` for root. Reject absolute paths, `.` and parent traversal for working directories and repository programs. Search upward through root for programs containing `/`. Otherwise use system lookup. Signals return `-1`.

**Scoped inspections**

Apply exceptions before filtering. `narrow` keeps selected paths, ancestors, descendants, root and spec in both lists. Empty selections keep everything.

`inspect_rules` also keeps shared module stems and incoming violations at caller locations. Prefer `check-with-targets` for scoped checks. List rules whose outside findings lack evidence in `untraced`. Empty evidence means local only.

Validate every zero-based position against the finding file’s non-test references, including imports, even on direct matches. Any candidate file under the selection qualifies, including a second file in a layer instance where the rule sees only the first.

**Repository queries**

Include descendants across occupied instances. Mark production sources and untracked files independently. Ignored files remain present but supply no checks or directives. Exclude test sites. Remap syntax piece parents after filtering, preserving declaration IDs.

For a multi-file target, return the first file in each innermost layer instance and the first unplaced file, in encounter order. Keep the reached path separate from the defining path and preserve re-export origins. Keep implemented targets in order, including unresolved entries.

Resolve runtime calls separately from imports. Each endpoint lacking indexed production code yields a firm finding on the declaration.

**Exceptions and diagnostics**

Recognize `stopslop:allow` or `linter:allow` after `//`, `/*` or `#` and optional whitespace on the first line. Require declared rules and a reason after `--`. Leading directives cover statements, trailing ones their line. `-file` covers findings without lines too.

The first matching directive precedes `except` globs. Host diagnostics and firm findings stay open. Malformed directives suppress nothing. Flag each directive matching only firm findings per rule. Check unused exceptions only for completed checks.

Report parse failures, vacant patterns, unused languages and rules, unmatched scopes and sibling overlaps. Report each pair once with its first file and remaining count.

## No requirements

Callers format and lock specs. Exception ordering and execution limits are unspecified.
