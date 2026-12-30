---
template: concepts
directory: packages/io
dependencies:
  directories:
  - packages/io
reviewed:
  packages/io: 0081f13e4198e90b
---
# File reads under a trusted root

## Entities

| Entity | Definition | Parts |
| --- | --- | --- |
| `RootedError` | A filesystem failure or a rejected path, file or size beneath a trusted root. | — |
| `InputError` | A failed open or read with its underlying I/O error, or a byte limit exceeded by a file or stream. | — |
