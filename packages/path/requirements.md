# Requirements: path

What Go's `path` is, and Rust's standard library has not: paths whose names are apart by `/` on every system, as a
repository writes the paths of its files, and the globs that match them. Rust's `std::path` is the system's own, with
`\` on Windows. The spec's layers, a rule's files, a package manager's workspaces and the files of a package ask it.

## What it is given

Paths as text, from the root of a repository, `/` between their names: `src/lib.rs`, `packages/text`. The root is the
empty path. Nothing else: no disk, no system, no setting. The same question has the same answer on every system.

## What it gives back

1. **A directory**: the one a path is in.
2. **What a path is below a directory**, or that it is not inside it.
3. **A glob** read from its text, or why it is none; whether it matches a path; its text as written.

## Rules

**A directory** of a path is the path less its last name, as relative-path's `parent` has it, and the root of what
is in the root: `src` of `src/lib.rs`, the empty path of `lib.rs` and of the root itself.

**Below a directory**, a path is what is left of its text after the directory and a `/`: `src/lib.rs` of
`app/src/lib.rs` below `app`, nothing below `ap`, which is no name of it, and nothing below itself. All of a path is
below the root. Text is compared as written, where relative-path's `strip_prefix` compares names: `repo/a` is not
below `/repo`.

**A glob** matches the whole of a path: `*` is any text within one name, and never crosses `/`, as in Go's
`path.Match`; `**` is any number of whole names; `?`, `[...]` and `{a,b}` as a shell has them. `src/*.rs` matches
`src/lib.rs` and not `src/glob/mod.rs`; `src/**/*.rs` matches both. A text that is no glob, an unclosed `[`, is
refused with why.

## No requirements

- The system's paths, `\` on Windows, and the disk: those are `std::path` and `std::fs`.
- What relative-path already gives of a slash path: its names, its last name, its ancestors, two joined, one in
  another by its names. It is used as it is, and nothing of it is written again here.
