---
template: use-case
directory: domain/workflows
dependencies:
  files:
  - domain/workflows/crates/workflow/src/submission.rs
  - domain/workflows/crates/workflow/src/verify.rs
reviewed:
  domain/workflows/crates/workflow/src/submission.rs: c22aca61a6282835
  domain/workflows/crates/workflow/src/verify.rs: 1479f16c9b148fa6
---
# Require evidence before advancing

## What

A reviewer can tell what the agent delivered and why the task advanced or stopped.

## How

The agent submits named outputs at the current task position. Stopslop checks the values and the files. A failed check leaves the task pending. Before a read-only task takes over, the last writer must pass earlier checks and preserve required changes. A single group advances after the final check. The main agent reviews parallel contributions together.

For a knowledge workflow, compare the graph name and ontology with the planning decision. Check the revision and the order of the overview. Replay the scenarios of every related flow. If the agent reports a different outcome or skips a case, return the task for correction.

## Why

A valid submission can still answer the wrong question. The reviewer compares the result with the Goal.