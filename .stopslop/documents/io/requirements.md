---
template: requirements
directory: packages/io
dependencies:
  directories:
  - packages/io
reviewed:
  packages/io: 0081f13e4198e90b
---
# Bounded reads and line output

## What it is given

Supply a byte limit with either a trusted root and slash-separated relative path, or a filename and fallback stream. Output helpers take a writer and text, a write result or text for terminal display.

## What it gives back

Reads return all bytes on success. Rooted reads report `RootedError`. Named files and streams report `InputError`, preserving the underlying I/O error when available. Output helpers return escaped text or write status.

## Rules

- `read_input` reads the supplied stream for `-`. Other paths open directly and leave the stream untouched. Distinguish `Open`, `Read` and `Limit` failures.
- Both readers accept the exact byte limit and read at most one extra byte. An empty stream succeeds at a zero limit.
- `read_rooted` rejects absolute paths, empty components, `.`, `..`, backslashes, colons and NULs as `InvalidInput`. Preserve filesystem errors including `NotFound`.
- `read_rooted` requires regular files beneath the root and rejects symlinks in every relative component. On Unix, these reads require exactly one hard link and reject FIFOs without blocking.
- For rooted reads, excess reported size yields `TooLarge`. Excess bytes read yield `LimitExceeded`.
- `line` trims trailing whitespace and adds one LF without escaping. `line` and `written` return `true` on success, `false` on broken pipes and propagate other errors.
- `terminal_text` escapes controls except LF and tab.

## No requirements

Callers choose root, decoding, repository policy and diagnostics. Escape untrusted output and propagate write errors for mandatory prompts. On non-Unix systems, keep the tree stable through opening.
