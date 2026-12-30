---
template: requirements
directory: domain/knowledge/crates/ontology
dependencies:
  directories:
  - domain/knowledge/crates/ontology
reviewed:
  domain/knowledge/crates/ontology: 911ccf406e678b94
---
# Model a software decision

## What it is given

A directed relationship, its wording or proposed rationale, optional word senses and any policy. A procedure supplies its own evidence, step references, named integer inputs and initial state.

## What it gives back

Stable claim IDs and views grouped by noun and verb ancestry. A policy check reports whether a rule applies and what follows. A simulation returns the order of visits, each decision and the resulting state.

## Rules

Keep meanings local to each occurrence. A price and an email can both follow “has” without sharing a parent. Leave an uncertain meaning open. A broader view can put two approvals on one edge. Each threshold still applies only to its own claim.

Keep a missing observation distinct from a negative answer. Preserve units and decimal thresholds. An operation can exist alongside a requirement to perform it. Hold conflicting interpretations for review, even if an earlier claim is withdrawn and later restored. A proposal cannot grant permission or become an execution step. Refining its word senses preserves its identity. Reject a conflicting rationale until the author resolves it.

A step uses a positive, unconditional, sourced description. Apply assignments together, then choose the successor. Revisiting a step produces a new frame. Reject broken paths, unknown inputs, unsafe arithmetic and traversals beyond 256 visits.

## No requirements

The caller checks the text against the source. People decide whether the interpretation is faithful. A simulation has no external effects.