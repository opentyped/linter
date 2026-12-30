---
template: requirements
directory: packages/position
dependencies:
  directories:
    - packages/position
reviewed:
  packages/position: 751d6198356b90a7
---
# Lines and byte spans

## What it is given

Text, one-based lines, zero-based byte offsets and ranges.

## What it gives back

Adjacent lines, indexes, points, selected lines, counts and containment results.

## Rules

- Display and serialize lines numerically. Line 1 has index 0 and no predecessor.
- Line counts and containment include both endpoints. Clip the requested radius on each side to `1..=u32::MAX`.
- Select available lines in order, treating start zero as one. Reversed ranges count and select nothing. Strip LF or CRLF, preserving blank lines without adding one after a final newline.
- Byte spans include the start and exclude the end. `hold` requires one stored span to contain the entire query. `inside` asks whether the query contains a whole stored span.

## No requirements

Callers identify sources and handle missing lines. No character columns.