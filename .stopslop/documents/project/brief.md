---
template: use-case
directory: '.'
dependencies:
  files:
  - domain/workflows/workflow/skills/purpose/goal.yml
  - domain/workflows/workflow/tasks/describe/requirements.yml
  - domain/workflows/workflow/tasks/design/interview.yml
reviewed:
  domain/workflows/workflow/skills/purpose/goal.yml: d751c4010fbf086f
  domain/workflows/workflow/tasks/describe/requirements.yml: 931da101c221e28e
  domain/workflows/workflow/tasks/design/interview.yml: 81e5531e9e878622
---
# Decide what a request means

## What

An owner can tell a new agent which outcome to preserve and what can wait.

## How

The agent reads the Goal. The owner describes a recent problem. The agent states the expected outcome and a refusal case. If the two examples leave a material choice open, the agent asks the owner for a decision. Otherwise the agent drafts a requirement. The owner checks the draft against the Goal.

## Why

An instruction to remove a wrapper can preserve a feature. An instruction to retire that feature changes the product. The owner needs to spot that difference before design starts.