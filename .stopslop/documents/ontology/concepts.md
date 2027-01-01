---
template: concepts
directory: domain/knowledge/crates/ontology
dependencies:
  directories:
  - domain/knowledge/crates/ontology
reviewed:
  domain/knowledge/crates/ontology: c1cc3d8f460cdcff
---
# Relationships and behavior

## Entities

| Entity | Definition | Parts |
| --- | --- | --- |
| `Sense` | One meaning in the noun or verb vocabulary. | — |
| `Concept` | A noun or verb with its chosen ancestry, or an unresolved term. | `Sense` |
| `Triple` | A subject, verb and object with named values for the roles of the relationship. | — |
| `Op` | A scalar comparison such as equality or a lower bound. | — |
| `Test` | A comparison of one observed field with a literal and an optional unit. | `Op` |
| `Rule` | The conditions, timing and effect of a policy. | `Test` |
| `Scenario` | Observed values and events. A linked check sees the action it guards. | — |
| `Evidence` | One quotation tied to a position and a reviewed document revision. | — |
| `Assertion` | A relationship with either supporting quotations or one proposed design rationale. | `Triple`, `Rule`, `Evidence` |
| `Pending` | An alternative interpretation and the current or withdrawn claims it challenges. | `Assertion` |
| `Node` | A graph name paired with an entity name in that graph. | — |
| `Step` | One visit to a node, local changes and a next step, branch or outcome. | `Node` |
| `Flow` | The entry point, named steps, initial state and scenarios of a procedure. | `Step` |
| `Procedure` | A flow with evidence for its ordering and decisions. | `Flow`, `Evidence` |
| `Property` | A field with a type, whether it is required, allowed choices and constraints on related values. | — |
| `EntityType` | A class of nouns with a common meaning and permitted properties. | `Property` |
| `Relation` | A directed link with allowed endpoints and typed relationship fields. | `Property` |
| `Group` | The parent type and relationship that can group a card. | — |
| `Rows` | The relationship and fields that supply a card’s rows. | — |
| `Link` | The label and appearance of a relationship between cards. | — |
| `Display` | Which type gets a card, how to draw each card and which view opens first. | `Group`, `Rows`, `Link` |
| `Ontology` | The types, permitted relationships, modeling instructions and optional card view for a domain. | `EntityType`, `Relation`, `Display` |
| `Schema` | The checked types and relationships used to validate both the display and individual claims. | `EntityType`, `Relation` |
| `Entity` | One typed noun with its property values and optional word sense. | — |
| `Entities` | Declared items indexed by noun and meaning. Both active and competing claims must identify their endpoints here. | `Entity`, `Schema` |
| `ReadingGuide` | The graph’s named containers, ordered overview and questions for the owner. Each container lists the entities a reader should see together. | — |
| `Graph` | A connected answer to one question under one named ontology. | `Entity`, `Assertion`, `Pending`, `ReadingGuide` |
| `Simulation` | Outcomes of active rules for one set of observations. | `Graph`, `Scenario` |
| `Edge` | One displayed relationship with the identities of its concrete claims. | — |
| `Projection` | The graph’s relationships grouped at a chosen depth. | `Edge` |
| `Frame` | The state and decision at one visit to a step. | — |
| `Trace` | One simulated sequence of visits and its final outcome. | `Frame` |