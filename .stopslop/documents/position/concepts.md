---
template: concepts
directory: packages/position
dependencies:
  directories:
  - packages/position
reviewed:
  packages/position: 7ecb4e6ee8fc1f9b
---
# Source coordinates

## Entities

| Entity | Definition | Parts |
| --- | --- | --- |
| `Line` | A one-based line number. | — |
| `Lines` | An inclusive line range. | `Line` |
| `LineIndex` | Byte offsets just after line feeds, plus the length of the original text. | `Line`, `Lines` |
| `Point` | A line and absolute byte offset. | `Line` |
| `Span` | A half-open byte range. | — |
| `Spans` | Byte ranges ordered by start. | `Span` |