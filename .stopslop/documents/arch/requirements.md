---
template: requirements
directory: domain/linting/crates/arch
dependencies:
  directories:
  - domain/linting/crates/arch
reviewed:
  domain/linting/crates/arch: 02b9d2d7011bb372
---
# Project discovery, locks, checks and architecture maps

## What it is given

Supply a starting directory and module cache. Checks require Git and a trust decision. Maps use one snapshot.

## What it gives back

`find` returns the nearest project or none. `open` fails with `not_found` and `missing_spec` on absence. `inspect` returns selected results with the snapshot without running programs. `inspect_in` retains incoming violations.

## Rules

**Projects and edits**

Search upward for `.stopslop/stopslop.spec` through the Git or filesystem root. Reject symlinked project directories or specs and stop on read errors.

Initialize only outside existing projects. Pin all catalog languages matching Git-listed files, `cycles "files"` and `versions` before writing. Require a language and both rules.

Validate additions together, including language name conflicts. Return only new entries. `rewrite`, `replace` and `add` preserve the lock. `extend` refreshes matching locks or reports whether editing restored approval.

**Locks and queries**

Verify `.stopslop/stopslop.lock` offline against the SHA-256 of exact spec bytes and the complete remote URL set. Reject extra pins and undeclared checks. Distinguish missing, outdated and unreadable locks.

Pin each HTTPS URL once. Prefer previous pins, then release digests. Fetch unknowns or refresh all on request. Verify remote bytes. Load local modules using the checkout rules in `source/requirements`.

Serialize writes. Reject unsafe paths and intervening edits. Prepare pins before replacing the spec. Discard unpublished drafts. If lock installation fails, restore or remove the spec when safe and report rollback failures.

Placement and description accept previous pins. Stop at the first language match or error. Rule descriptions take precedence and include the component digest.

**Checks**

Apply exclusions and test scopes to tracked and addable untracked files. Reject included nested repositories and installed or built trees. Without trust, skip and name rules with program permissions.

`lint` reports firm findings by document ID and changed or missing linked path. Each linked directory has one 16-character review digest covering sorted Git-visible paths and full file hashes. Renames flag the directory once. Report template failures independently at `.stopslop/documents/<id>.md`.

`check` adds formatting findings. Automatic checks always reassess locks, documents and formatting. Reuse successful program-free reports for under a minute only when project, spec, files, untracked set and modules match. Explicit checks rerun.

**Architecture map**

Group production code by nearest explicit level declaration, otherwise innermost layer or `Unassigned`. Restating a level splits units. Keep wildcard instances distinct. Rank dependencies below consumers within levels, tying cycles. Include runtime calls. Rank nested siblings independently.

## No requirements

Callers choose refresh policy. Parsers interpret files. The host applies exceptions.
