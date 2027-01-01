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
  domain/workflows/crates/workflow/src/submission.rs: c22aca61a6282835
  schema.sql: e399f0eac1267fdf
---
# Explain an interrupted run

## What

A maintainer can tell why a task stopped and what to do next.

## How

Open **Runs** and check the pending task and its last verdict. Read the recorded instructions for that position when available. Rejected evidence needs correction. A blocked submission needs the missing input. Look up related log events by run or assignment.

An unanswered question is one possible cause of a block. A blocked submission records a reason. The reason can identify an unavailable check. If a required test command could not start, restore it before retrying. A test command that ran and failed leads to rejection.

## Why

The owner can distinguish a failed check from an unanswered question. A gap in the activity feed cannot prove a step succeeded.