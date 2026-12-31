---
template: use-case
directory: '.'
---
# Make a first change in an unfamiliar project

## What

A new agent should be able to propose one useful change, show its impact and let the owner decide.

## How

The owner sets the Goal. The Goal guides design and review. Design produces a requirement that describes a promised result. The knowledge graph explains the design decision behind that promise. The agent uses code search and an architecture check. A workflow uses skills to produce a reviewable change. Code search identifies affected callers. An architecture check identifies violations. The owner compares the change, callers and violations against that requirement before deciding. The owner can decline the change even when checks pass.

Approval allows the owner to request application. Declining keeps the checkout unchanged.

## Why

A fresh checkout should explain why a feature exists, how it works and who may change it.