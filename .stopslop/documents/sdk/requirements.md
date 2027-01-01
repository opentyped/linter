---
template: requirements
directory: domain/linting/crates/sdk
dependencies:
  files:
  - domain/linting/crates/arch/tests/rules.rs
  - domain/linting/rule.wit
  directories:
  - domain/linting/crates/sdk
reviewed:
  domain/linting/crates/arch/tests/rules.rs: a9f113bc378f8bdc
  domain/linting/crates/sdk: 25fe837d2685c6a8
  domain/linting/rule.wit: 269218b3923e6f7c
---
# The rule SDK contract

## What it is given

Register a Rust check with `sdk::rule!(check)`. The host supplies one directive’s JSON settings, area, repository queries and program access.

## What it gives back

`about` reads leading inner documentation, stripping one space per attribute and preserving blank lines. Return empty text for missing documentation or the token error on failure.

`check` returns ordered findings or one refusal. `check-with-targets` adds optional reference positions. Findings identify project paths or `.stopslop/stopslop.spec` and may include a line and repair hint. Firm findings cannot be excused.

## Rules

**Requests and scope**

Decode before invoking the check once with a fresh context. Explicit refusal takes precedence. Otherwise the first unread argument, property or nested directive invalidates all findings.

Include files across occupied instances. Production sources can also be untracked. Queries can reach beyond the area. Cache file metadata per invocation. Ignored files count as present. Invalid UTF-8 yields no text. Other read failures name the path.

Use slash-separated paths with empty root. Compare whole layer components. Files share a home when innermost instance and manifest paths match, including equal absences.

**Path selection**

An absent filter selects everything. Split alternatives on `|`. Match whole paths in input order. `*` stays within a component. `**` spans directories. Report invalid and unmatched patterns in written order, including duplicates. If `*.rs` misses but `src/lib.rs` exists, suggest `**/*.rs`. Keep a pattern with its own directory as written.

Module selection refuses the first invalid glob. Try directories outermost first, shared stem, then unit. First match wins. Root unit `.` makes no claim.

**Declarations and references**

Reject unknown kinds and, in areas with sources, kinds unsupported project-wide. Verify complete detection per file before counting. Exclude tests. Return the file declaration first. Preserve project-wide IDs and include out-of-line members in membership queries. Exclude receivers from parameter counts.

`Code::sites` numbers production references from zero, including imports. Record positions before filtering. Missing evidence differs from an explicitly local empty list. Group per file and key, keeping the first finding and all implicated positions.

Preserve immediate targets, defining files and re-export origins. Namespace conclusions must hold for every candidate. Use the first name pattern matching a qualified prefix, package or origin. In a name, `*` can cross `/`. Match the fixed parts in order without overlap. For example, `a*a` matches `aa` and rejects `a`. Exempt bare names targeting project files. Distinguish calls from value uses and retain repeated sites.

**Packages**

Use the nearest same-language manifest. Include inherited dependency details, replacements and workspace offers. Registry peers constrain versions without counting as published dependencies.

**Programs**

Resolve output paths relative to the working directory. Propagate host refusals. Nonzero exits and signals normally fail. Show up to 20 lines of stderr, falling back to stdout.

For formatters, status 0 requires blank stdout. Status 1 requires a nonempty list of known files. Preserve spaces and duplicates. Any inconsistency replaces the entire list with one failure.

## No requirements

The host controls permissions, exceptions, spec line numbers, sorting and deduplication.
