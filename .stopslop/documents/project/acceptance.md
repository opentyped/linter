---
template: use-case
directory: '.'
---
# Decide whether a change is worth keeping

## What

The owner can judge one proposed change against the Goal, its effect on existing users and the cost of maintaining it.

## How

A developer uses code search to identify the callers affected by a change. An architecture check gives the developer a report of boundary violations. An agent uses a workflow to produce a reviewable change. A reviewer uses source review to record feedback on the code. The owner uses the knowledge graph to explain a design decision.

## Why

The owner decides whether to accept the change. Each piece of evidence informs that decision. A passing check cannot decide whether a feature belongs in the project.