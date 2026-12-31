---
template: use-case
directory: domain/workflows
dependencies:
  files:
  - domain/workflows/crates/workflow/src/submission.rs
  - domain/workflows/crates/workflow/src/verify.rs
reviewed:
  domain/workflows/crates/workflow/src/submission.rs: f35291fe17c1a990
  domain/workflows/crates/workflow/src/verify.rs: 49b3453db807bca1
---
# Require evidence before advancing

## What

A reviewer can tell what the agent delivered and why the task advanced or stopped.

## How

The agent submits the named outputs. Stopslop checks their structure and the files in the checkout. A failed check leaves the task pending. After the groups finish, the coordinator reviews the accepted contributions.

For a knowledge workflow, compare the graph name and ontology with the planning decision. Check the revision and the order of the overview. Replay the scenarios of every related flow. If the agent reports a different outcome or skips a case, return the task for correction.

## Why

A valid submission can still answer the wrong question. The reviewer compares the result with the Goal.