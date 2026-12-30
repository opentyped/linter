---
template: requirements
directory: packages/hash
dependencies:
  directories:
    - packages/hash
reviewed:
  packages/hash: 68690f1545606fe5
---
# SHA-256 values and verification

## What it is given

Bytes, a readable stream, ordered byte slices, a 32-byte digest or hex text.

## What it gives back

A digest, its bytes or hex, or a verification result.

## Rules

- `of` and `check` apply SHA-256 to raw bytes. `read` hashes the same bytes through EOF without buffering the whole stream. A read failure returns the I/O error without a partial digest.
- `of_parts` prefixes each slice with its byte count in 8 big-endian bytes. One empty slice differs from none.
- Parse exactly 64 hex digits in either case. Display and serialized records require lowercase.
- `Malformed` preserves input and cause. `Mismatch` shows both digests in hex.

## No requirements

Callers supply expected digests. Other algorithms are outside scope.
