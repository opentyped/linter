---
template: use-case
directory: domain/workflows
dependencies:
  files:
  - domain/indexing/crates/store/src/logs/entry.rs
  - domain/workflows/crates/workflow/src/submission.rs
  - schema.sql
reviewed:
  domain/indexing/crates/store/src/logs/entry.rs: 25787b37efb0576c
  domain/workflows/crates/workflow/src/submission.rs: f35291fe17c1a990
  schema.sql: 9d746c021438fdce
---
# Explain an interrupted run

## What

A maintainer can tell why a task stopped and what to do next.

## How

The maintainer checks the run status and reads the submission verdict. A rejected submission needs corrected evidence. A blocked submission needs the missing input. The maintainer can inspect related log entries by run or assignment when available.

An unanswered question is one possible cause of a block. A blocked submission records a reason. The reason can identify an unavailable check. If a required test command could not start, restore it before retrying. A test command that ran and failed leads to rejection.

## Why

The owner can distinguish a failed check from an unanswered question. A gap in the activity feed cannot prove a step succeeded.