---
template: use-case
directory: domain/workflows
dependencies:
  files:
  - domain/workflows/crates/workflow/src/submission.rs
  - domain/workflows/crates/workflow/src/verify.rs
reviewed:
  domain/workflows/crates/workflow/src/submission.rs: f35291fe17c1a990
  domain/workflows/crates/workflow/src/verify.rs: f19096b54e5c9317
---
# Require evidence before advancing

## What

A reviewer can see what an agent delivered and why a task advanced or stopped.

## How

The agent submits task outputs. Stopslop checks the output contract. If required evidence is missing, Stopslop rejects the submission and leaves the task pending. Otherwise, when verification passes, Stopslop records the accepted outputs. After all groups finish, the coordinator reviews the contributions and prepares the handoff.

## Why

A claim of completion gives the next agent nothing to inspect. Output validation checks the agreed contract. A reviewer still judges whether the work solves the right problem.