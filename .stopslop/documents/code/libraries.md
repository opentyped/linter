---
template: process
directory: '.'
dependencies:
  files:
  - .stopslop/stopslop.spec
  - domain/workflows/crates/workflow/src/claim.rs
  - domain/workflows/crates/workflow/src/cleanup.rs
  - domain/workflows/crates/workflow/src/database/assignments.rs
  - domain/workflows/crates/workflow/src/start.rs
  - packages/error/Cargo.toml
  - packages/git/Cargo.toml
  - packages/git/src/repository.rs
  - packages/git/src/worktree.rs
  - packages/hash/Cargo.toml
  - packages/io/Cargo.toml
  - packages/path/Cargo.toml
  - packages/position/Cargo.toml
  - packages/text/Cargo.toml
reviewed:
  .stopslop/stopslop.spec: 70995cf826a53ec7
  domain/workflows/crates/workflow/src/claim.rs: 31c867395188c68c
  domain/workflows/crates/workflow/src/cleanup.rs: e482c493e3225021
  domain/workflows/crates/workflow/src/database/assignments.rs: ad000387935b83ba
  domain/workflows/crates/workflow/src/start.rs: 430235dc57e7521c
  packages/error/Cargo.toml: facb849fb59c4b2b
  packages/git/Cargo.toml: a342f900b982990b
  packages/git/src/repository.rs: 9e21f08cf9030611
  packages/git/src/worktree.rs: fc10a0a0be13d6b9
  packages/hash/Cargo.toml: 3a61b4354bb65f19
  packages/io/Cargo.toml: 35a2cc6d6f22a1fe
  packages/path/Cargo.toml: 4844de7c6c1200cb
  packages/position/Cargo.toml: d23922a8f19bbd5d
  packages/text/Cargo.toml: e88d22def12f79ac
---
# What belongs outside a product domain?

## Steps

Use a shared package when a caller can describe the job without naming a Stopslop policy. The manifest identifies the library. Source links identify the implementation.

### Packages

| Package | Responsibility |
| --- | --- |
| `error` | Classify failures and supply a safe message for callers. |
| `hash` | Compute, format and check SHA-256 digests. |
| `io` | Read bounded files under a directory and write output streams. |
| `path` | Match repository paths and glob patterns across platforms. |
| `position` | Translate between text offsets, spans and line numbers. |
| `snapshots` | Retain private Git snapshots, isolate checkouts and compare changes. |
| `text` | Split names and match whole terms using consistent naming conventions. |

### Behavior

The workflow keeps the baseline, assigns a private checkout to each writer and shares a clean checkout among readers in the same stage. Before accepting a proposal, the library checks the checkout owner, detached HEAD, index and visible files. A staged edit alone can invalidate a proposal even when visible files still match.

| Decision owner | Operation | Implementation | Result and limits |
| --- | --- | --- | --- |
| Workflow execution | Capture the baseline | `snapshots` | Retain a private reference for the starting files without moving the current branch. |
| Workflow execution | Release the baseline | `snapshots` | Remove the private reference set for this run. Worktrees must already be released. A failed cleanup can leave a baseline without a saved run. |
| Workflow execution | Isolate changes | `snapshots` | Allocate an isolated working directory at the assigned snapshot. |
| Workflow execution | Release a checkout | `snapshots` | Remove a verified temporary checkout. The checkout must match its expected snapshot. |

## Checks

Start two runs in the same project. With all three writable checkouts occupied, a read-only group can still claim its shared checkout. Finish one writer and check that another can start.

A common helper can have many callers. Dependency counts alone do not assign it to the most frequent caller.

A single group publishes its verified snapshot after the last task, even if a reader finishes the group. When parallel groups change the same line, the merge pauses. The main agent resolves the conflict in the review checkout. The snapshot library captures that resolution before the next contribution.

Try cancelling a run with two checkouts and an unsaved change in the second. Both checkouts should remain. Cleanup locks and inspects every distinct checkout before it releases the first.
