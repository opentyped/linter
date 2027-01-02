---
template: concepts
directory: domain/knowledge/crates/knowledge
dependencies:
  directories:
  - domain/knowledge/crates/knowledge
reviewed:
  domain/knowledge/crates/knowledge: e7fd26a909dbcc20
---
# A project design and its sources

## Entities

| Entity | Definition | Parts |
| --- | --- | --- |
| `Citation` | A requested quotation from one document, with a byte position when the text repeats. | — |
| `Location` | A project file, optionally narrowed to a qualified declaration or a range of lines. | — |
| `Anchor` | A reviewed source location with its identity and content fingerprint. | `Location` |
| `Target` | A concept, assertion or local flow step that a note or code link identifies. | — |
| `State` | Whether the source is current, changed, missing, ambiguous or unavailable. | — |
| `Status` | The state of one anchor and its current line when known. | `State` |
| `AnchorChecks` | The anchors for one file paired with their original result slots. | `Anchor`, `Status` |
| `CodeReference` | An implementation link and its current status. | `Target`, `Anchor`, `Status` |
| `Receipt` | A saved design revision and the IDs of affected claims, flows, links or the individual note. | — |
| `Note` | A user or agent comment on one item, retaining the original graph node when it targets a flow step. | `Target` |
| `GraphEntry` | A graph’s exact, case-sensitive name, its ontology, purpose and saved versions. Use the graph name to open the working copy. | — |
| `DocumentReview` | Document titles and the relationships that need another reading. | — |
| `EntityIndex` | The ontology definitions, entity IDs and word meanings for this view. A saved revision uses the vocabulary frozen with it. | — |
| `KnowledgeView` | A graph with named containers, entities, evidence, related flow steps, notes and code links. | `EntityIndex`, `DocumentReview`, `Note`, `CodeReference` |
| `Browse` | A request for part of a graph by entity name, ID, text, document or linked source. | — |
| `FlowLink` | A visit to one entity in a named graph. | — |
| `FlowView` | A process with its own source, revision, resolved nodes, notes and code links. | `Note`, `CodeReference` |