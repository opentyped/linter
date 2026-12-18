# Concepts: what is written and read

`io` is what the standard library's `std::io` would have, and has not. Its subject is a stream of bytes and what
writes to it or reads from it; its boundary is Go's `io` and Rust's `std::io`: it takes a writer or a reader, and
knows nothing of what is in the text, of a terminal, of a file or of a program. Where text is cut or judged, that is
`text`'s.

## The concepts

| Concept | What it is | What it alone answers for | Can be asked |
|---|---|---|---|
| `line` | a line said to a writer | that a reader gone is no error, and only that | `line(out, text)` → whether it is still read, or the failure |

## What it would hold next

Each would fit under it without changing what is there: a writer that counts what it took; a reader of lines that
keeps their ends; copying a reader to a writer up to a size; a writer to many at once (Go's `MultiWriter`); a
reader that stops at a size (Go's `LimitReader`); a whole reader read into text, with how much is too much.

## Decided

- A broken pipe is the one failure that means the reader is gone: every other kind is returned, so that a full disk
  is never taken for a `| head`.
- The blanks a text ends in are not written: answers are written whole, and often end their own line.
