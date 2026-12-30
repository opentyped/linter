---
template: concepts
directory: packages/position
dependencies:
  directories:
    - packages/position
reviewed:
  packages/position: 751d6198356b90a7
---
# Source coordinates

## Entities

| Entity | Definition | Parts |
| --- | --- | --- |
| `Line` | A one-based line number. | — |
| `Lines` | An inclusive line range. | `Line` |
| `Point` | A line and absolute byte offset. | `Line` |
| `Span` | A half-open byte range. | — |
| `Spans` | Byte ranges ordered by start. | `Span` |