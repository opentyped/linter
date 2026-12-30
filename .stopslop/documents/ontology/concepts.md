---
template: concepts
directory: domain/knowledge/crates/ontology
dependencies:
  directories:
  - domain/knowledge/crates/ontology
reviewed:
  domain/knowledge/crates/ontology: 911ccf406e678b94
---
# Relationships and behavior

## Entities

| Entity | Definition | Parts |
| --- | --- | --- |
| `Sense` | One meaning in the noun or verb vocabulary. | — |
| `Concept` | A noun or verb with its chosen ancestry, or an unresolved term. | `Sense` |
| `Triple` | A directed statement with a subject, verb, object and any other participants. | — |
| `Rule` | The conditions, timing and effect of a policy. | — |
| `Evidence` | One quotation tied to a position and a reviewed document revision. | — |
| `Assertion` | A relationship with either supporting quotations or one proposed design rationale. | `Triple`, `Rule`, `Evidence` |
| `Pending` | An alternative interpretation and the current or withdrawn claims it challenges. | `Assertion` |
| `Step` | One use of an assertion with local state changes and a next step, branch or outcome. | — |
| `Flow` | A procedure’s entry point, named steps, initial state and scenarios. | `Step` |
| `Procedure` | A flow with evidence for its ordering and decisions. | `Flow`, `Evidence` |
| `Graph` | A project’s assertions, proposed changes, prerequisite links, procedures and open questions. | `Assertion`, `Pending`, `Procedure` |
| `Edge` | One displayed relationship with the identities of its concrete claims. | — |
| `Projection` | The graph’s relationships grouped at a chosen depth. | `Edge` |
| `Frame` | The state and decision at one visit to a step. | — |
| `Trace` | One simulated sequence of visits and its final outcome. | `Frame` |