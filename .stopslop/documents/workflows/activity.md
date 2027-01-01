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
  domain/workflows/crates/workflow/src/submission.rs: 9d7e1215b9a23b3e
  schema.sql: e399f0eac1267fdf
---
# Explain an interrupted run

## What

A maintainer can tell why a task stopped and what to do next.

## How

Open **Runs** and check the pending task and its last verdict. Read the recorded instructions for that position when available. Rejected evidence needs correction. A blocked submission needs the missing input. Look up related log events by run or assignment.

Read the recorded reason for a block. The agent may need an answer or a missing tool. If the task advanced while a check ran, refresh the assignment. If a required test command could not start, restore it before retrying. A test command that ran and failed leads to rejection.

## Why

The owner can distinguish a failed check from an unanswered question. A gap in the activity feed cannot prove a step succeeded.