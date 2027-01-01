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
  domain/workflows/workflow/tasks/describe/requirements.yml: d6f5cc45b723a60f
  domain/workflows/workflow/tasks/design/interview.yml: e28cfcfd88ff06dc
---
# Decide what a request means

## What

An owner can tell a new agent which outcome to preserve and what can wait.

## How

Read the Goal with the owner. Use the `requirements` skills to guide the interview. Ask who needs the change, what they do today, what should happen next and which case must be refused. Use their words for the people, actions and records involved.

Check one success and one refusal. Resolve choices that affect the outcome with the owner. Ask the owner to check the brief against the Goal. Publish the brief before blind design. Give designers only that brief, without checkout paths or private instructions. Use its terms and relationships to sketch the first graph.

## Why

An instruction to remove a wrapper can preserve a feature. An instruction to retire that feature changes the product. Give the owner an example of each before design starts.