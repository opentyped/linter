---
template: use-case
directory: '.'
dependencies:
  files:
  - domain/workflows/workflow/skills/purpose/goal.yml
  - domain/workflows/workflow/tasks/describe/requirements.yml
  - domain/workflows/workflow/tasks/design/interview.yml
reviewed:
  domain/workflows/workflow/skills/purpose/goal.yml: 1671af48e339a122
  domain/workflows/workflow/tasks/describe/requirements.yml: f4a3546c4f0fa069
  domain/workflows/workflow/tasks/design/interview.yml: 50379ced646d5a0c
---
# Decide what a request means

## What

An owner can tell a new agent which outcome to preserve and what can wait.

## How

Read the Goal with the owner. Use the `requirements` skills to guide the interview. Ask who needs the change, what they do today, what should happen next and which case must be refused. Use their words for the people, actions and records involved.

Check one success and one refusal. Resolve choices that affect the outcome with the owner. Draft a requirement and ask the owner to check it against the Goal. Use the agreed terms and relationships to sketch the first graph.

## Why

An instruction to remove a wrapper can preserve a feature. An instruction to retire that feature changes the product. Give the owner an example of each before design starts.