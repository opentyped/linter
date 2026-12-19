# Requirements: position

What Go's `go/token` and `text/scanner`'s `Position` are, and Rust's standard library has not: where something is in
a text. Rust's `str` counts bytes and has `lines()`, and says no more of a place. A language's reader asks it of what
it reads, a rule of what it finds, the graph and the store of what they keep, and a spec of where it is wrong.

## What it is given

Numbers that are places in a text: a line, counted from 1; a byte, counted from 0; a run of either. A text and a
byte in it. Nothing else: no language, no file, no disk.

## What it gives back

1. **A line**: shown, sent and kept as its number; the next one; where it is among a text's lines, from 0.
2. **Lines**: a run of whole lines, first to last; how many; whether a line is one of them.
3. **A point**: a place in a text, its line and its byte.
4. **A span**: a run of bytes, from its start up to its end and without it; whether a byte is one of them.
5. **Spans**: runs of bytes, asked whether one holds all of a span, or one is all inside it.

## Rules

**Lines** are counted from 1, as an editor shows them and a compiler tells them; bytes from 0, as `str` indexes
them. A line is its number to whoever shows, sends or keeps it: `12`, not a structure that holds it.

**A run of lines** holds its first and its last: one line is a run whose first is its last. A run of bytes holds
its start and not its end, as Rust's `Range` and Go's `token.Pos` ranges do.

**Spans** hold a span where one of them starts at or before it and ends at or after its end; one is inside a span
where it starts at or after its start and ends at or before its end.

## No requirements

- A file, its path or its language: a position is a place in any text, and who holds it says of which.
- A column counted in characters, as an editor shows it: nothing asks for one yet.
