---
template: use-case
directory: '.'
---
# Trace a result after a search refresh

## What

A maintainer can trace a patch to its task even after rebuilding the code index.

## How

Code search indexes code from the checkout. An index refresh preserves run history and log entries. Read the original request in workflow_run. Use workflow_stage to find the stage that produced the snapshot. Use workflow_assignment to identify the assignment for a group or review. A submission represents one attempt at a task and records its verdict. Only a passing submission can publish an output. An accepted output can be a JSON artifact or a patch.

## Why

The activity feed displays recent log entries. A full queue can drop events. Read the submission verdict before assuming a task passed.