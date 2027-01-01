---
template: concepts
directory: domain/parsing/crates/download
dependencies:
  directories:
  - domain/parsing/crates/download
reviewed:
  domain/parsing/crates/download: 1ca16dbb15185f83
---
# Download addresses and cache

## Entities

| Entity | Definition | Parts |
| --- | --- | --- |
| `Address` | One download URL beginning with `https://`, preserved as written. | — |
| `Cache` | A directory under the caller’s chosen cache home or the system default, with downloads keyed by the SHA-256 of their bytes. | — |
