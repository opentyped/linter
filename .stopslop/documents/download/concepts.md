---
template: concepts
directory: domain/parsing/crates/download
dependencies:
  directories:
    - domain/parsing/crates/download
reviewed:
  domain/parsing/crates/download: 846f7983c21f4de0
---
# Download addresses and cache

## Entities

| Entity | Definition | Parts |
| --- | --- | --- |
| `Address` | One download URL beginning with `https://`, preserved as written. | — |
| `Cache` | A directory of downloads keyed by the SHA-256 of their bytes. | — |
