---
template: concepts
directory: domain/parsing/crates/wasm
dependencies:
  directories:
    - domain/parsing/crates/wasm
reviewed:
  domain/parsing/crates/wasm: 9b49ef6bba4a4d03
---
# WebAssembly module locations and pins

## Entities

| Entity | Definition | Parts |
| --- | --- | --- |
| `Location` | A module’s file path or HTTPS address as written. | — |
| `Pin` | A module reference with a SHA-256 digest required for HTTPS and optional for files. | — |
| `PinMap` | A lock’s mapping from HTTPS addresses to required SHA-256 digests. | — |
