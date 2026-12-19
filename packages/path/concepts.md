# Concepts: slash-separated paths

`path` is what the standard library would have beside `std::path`, and has not: a path written with `/` whatever the
system, as text. Its boundary is Go's `path`, with `path.Match`: the names of a path and the glob that matches them.
Go's `path/filepath`, the system's paths and the disk, is not in it, and neither is what a path means to the spec, a
language or a package manager. relative-path holds the slash path itself (`RelativePath`: `components`, `file_name`,
`parent`, `ancestors`, `join`, `starts_with`), and its callers call it there: nothing of it is wrapped here.

## The concepts

| Concept | What it is | What it alone answers for | Holds | Can be asked | Needs |
|---|---|---|---|---|---|
| `directory` | the directory a path is in | that the root's is the empty path, as a repository writes the root | — | `directory(path)` | relative-path |
| `below` | what a path is below a directory | that a directory holds a path by its whole names, as text, and the root all | — | `below(path, directory)` | — |
| `Glob` | a pattern of paths, `*` within one name, `**` any number of them | which paths it matches | the matcher, and its text | read from text (`FromStr`), or why it is none; `matches(path)`; `as_str`, `Display` | `globset` |

The glob is `globset`'s, built so that `*` stops at `/`: nothing of matching is written here.

## What it would hold next

Each would fit under it without changing what is there: a set of globs asked at once (globset's `GlobSet`); a glob
that leaves out (`!`, as `.gitignore` writes it); the directory two paths share; the path from one directory to
another, with `..` (Go's `filepath.Rel`); whether a path is absolute (Go's `IsAbs`); the part of a glob before its
first wildcard, where a walk can start.
