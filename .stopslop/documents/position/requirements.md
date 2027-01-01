---
template: requirements
directory: packages/position
dependencies:
  directories:
  - packages/position
reviewed:
  packages/position: 7ecb4e6ee8fc1f9b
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
- `LineIndex` maps a byte offset to its cursor line. A position past the end stays on the final cursor line. In `a\n` the cursor ends on line 2, but only line 1 can be selected. Empty text has a cursor on line 1 and no selectable lines.
- `byte_range` returns all requested lines with their original endings. Return no range if either line is missing, zero or out of order.
- Byte spans include the start and exclude the end. `hold` requires one stored span to contain the entire query. `inside` asks whether the query contains a whole stored span.

## No requirements

Callers identify sources and handle missing lines. No character columns.