---
template: concepts
directory: domain/knowledge/crates/knowledge
dependencies:
  directories:
  - domain/knowledge/crates/knowledge
reviewed:
  domain/knowledge/crates/knowledge: 30cfdaec14ad69e8
---
# A project design and its sources

## Entities

| Entity | Definition | Parts |
| --- | --- | --- |
| `Citation` | A requested quotation from one document, with a byte position when the text repeats. | — |
| `Location` | A project file, optionally narrowed to a qualified declaration and an overload’s starting line. | — |
| `Anchor` | The position and content fingerprint of a reviewed file or declaration. | — |
| `Target` | A concept, assertion or local flow step that a note or code link identifies. | — |
| `Status` | How the current source compares with its reviewed anchor. | — |
| `CodeReference` | An implementation link and its current status. | `Target`, `Anchor`, `Status` |
| `Receipt` | A saved design revision and the IDs of affected claims, flows, links or the individual note. | — |
| `Note` | A user or agent comment on one item, retaining the original operation when it targets a flow step. | `Target` |
| `GraphEntry` | A working graph name and its saved revision names. | — |
| `KnowledgeView` | One revision’s graph, projected relationships, concepts, source freshness, notes and implementation links. | `Note`, `CodeReference` |