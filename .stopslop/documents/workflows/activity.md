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
  domain/workflows/crates/workflow/src/submission.rs: 205e2aa49bb96387
  schema.sql: e399f0eac1267fdf
---
# Explain an interrupted run

## What

A maintainer can tell why a task stopped and what to do next.

## How

Open **Runs** and check the pending task and its last verdict. Compare the recorded instructions at that position with the agent’s answer and the separate verification result. Rejected evidence needs correction. A blocked submission needs the missing input. Look up related log events by run or assignment.

Read the blocker to identify the missing answer or tool. If the task advanced while a check ran, refresh the assignment. If a required test command could not start, restore it before retrying. A test command that ran and failed leads to rejection.

## Why

The owner can distinguish a failed check from an unanswered question. A gap in the activity feed cannot prove a step succeeded.