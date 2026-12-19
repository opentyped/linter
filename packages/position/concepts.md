# Concepts: where something is in a text

`position` is what the standard library would have beside `str`, and has not: a place in a text, as a number that is
a type of its own. Its boundary is Go's `go/token` (a position in a text: its offset, its line and column, the table
of where each line starts) with `text/scanner`'s `Position`. What text is, its words and its names, is `text`'s; a
file, its path and its language are not in it: who holds a position says of what text it is.

## The concepts

| Concept | What it is | What it alone answers for | Holds | Can be asked | Needs |
|---|---|---|---|---|---|
| `Line` | a line of a text, counted from 1 | that it counts from 1, and is shown, sent and kept as its number | the number | `next()`; `previous()`, none before the first; `index()`, from 0, among a text's lines; made from and turned into a `u32`; shown (`Display`) and serialized as it | `serde` |
| `Lines` | a run of whole lines | that its first and last are both in it | its first and last `Line` | `one(line)`; `count()`; `holds(line)` | `Line` |
| `Point` | a place in a text | — (data) | its `Line`, its byte | — | `Line` |
| `Span` | a run of bytes, its end not in it | that its end is not in it | start, end | `holds(byte)`; `ALL`, every byte; made from a `Range` | — |
| `Spans` | runs of bytes, in the order they start | which of them holds what, each asked in a binary search | each, and how far those up to each reach | `hold(span)`: one holds all of it; `inside(span)`: one is all in it; made from any number of spans (`FromIterator`) | `Span` |

## What it would hold next

Each would fit under it without changing what is there: a column, counted in bytes or characters, beside a point's
line; the table of where each line of a text starts, asked the line and column of a byte in a binary search (Go's
`token.File`, and the `line-index` crate, the nearest published library, which is not in the cache, so it is not
used: it would serve where the line of many bytes of one text is asked, which `pack`'s `Text::line_of` answers by a
table of its own and `spec`'s `Line::at` by counting the breaks before each node);
a byte turned into a column in UTF-16, as the language server protocol counts it; a set of files laid end to end,
each a base of positions (Go's `token.FileSet`); a run of lines cut from a text.
