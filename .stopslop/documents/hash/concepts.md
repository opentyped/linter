---
template: concepts
directory: packages/hash
dependencies:
  directories:
    - packages/hash
reviewed:
  packages/hash: 68690f1545606fe5
---
# Content digests

## Entities

| Entity | Definition | Parts |
| --- | --- | --- |
| `Sha256` | A SHA-256 digest of bytes, a stream or length-prefixed parts. | — |
| `Malformed` | Invalid digest text and its decoding error. | — |
| `Mismatch` | The expected and observed hex digests from failed verification. | — |