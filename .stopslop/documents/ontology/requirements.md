---
template: requirements
directory: domain/knowledge/crates/ontology
dependencies:
  directories:
  - domain/knowledge/crates/ontology
reviewed:
  domain/knowledge/crates/ontology: c1cc3d8f460cdcff
---
# Model a software decision

## What it is given

A domain question, an ontology and typed entities. Each claim supplies wording or a proposed rationale, optional word senses and any policy. A procedure supplies its own evidence, step references, named integer inputs and initial state.

## What it gives back

Stable claim IDs and views grouped by noun and verb ancestry. A policy check reports whether a rule applies and what follows. A simulation returns the order of visits, each decision and the resulting state.

## Rules

An ontology defines its purpose, construction guidance, types, properties and directed relationships. A graph names one ontology. Declare each combination of source type, verb and destination type once. A display rule and a saved assertion must resolve that same combination. Check required values, allowed choices and references to existing values. A foreign key must name columns on the correct tables and pair each child column with a parent column in order. Reject wrong directions, unknown fields and disconnected groups. An alternative awaiting review cannot join two isolated groups.

An optional card view names one entity type. Check that the parent can point to the card, the card can point to each row and each line links two cards. For example, a table can list its columns and reference another table. Reject an unknown type, direction or field.

A container groups entities for display. Give each container a distinct name and at least one member. Reject missing entities and duplicate membership, including repeats within one group. An entity may stand alone. Membership supplies no evidence and cannot connect disconnected parts of the graph.

Keep meanings local to each occurrence. A broader view can put two approvals on one edge. Each threshold still applies only to its own claim. An overview lists distinct, sourced claim IDs in reading order. Removing a claim also removes it from the overview.

Check a permission’s prerequisites under its own action. For example, during review, the permission to save still checks whether review has finished. A false result blocks saving. A missing result leaves permission unknown. The rest of the simulation still sees the review action. Preserve units and decimal thresholds. Hold conflicting interpretations for review. A proposal cannot grant permission. Refining word senses preserves claim identity.

A flow owns its logic. Each step names an entity in a graph. Apply assignments together, then choose a successor. Revisiting a step produces a new frame. Reject broken paths, unknown inputs, unsafe arithmetic and traversals beyond 256 visits.

## No requirements

The caller checks the referenced graphs and source text. People judge the interpretation. A simulation has no external effects.