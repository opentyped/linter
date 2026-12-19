# Requirements: path

What Go's `path` is, and Rust's standard library has not: paths whose names are apart by `/` on every system, as a
repository writes the paths of its files, and the globs that match them. Rust's `std::path` is the system's own, with
`\` on Windows. The spec's layers, a rule's files, a package manager's workspaces and the files of a package ask it.

## What it is given

Paths as text, from the root of a repository, `/` between their names: `src/lib.rs`, `packages/text`. The root is the
empty path. Nothing else: no disk, no system, no setting. The same question has the same answer on every system.

## What it gives back

Nothing yet: what is asked of it comes to it, each with its rule here.

## No requirements

- The system's paths, `\` on Windows, and the disk: those are `std::path` and `std::fs`.
- What relative-path already gives of a slash path: its names, its last name, its parent, its ancestors, two joined,
  one in another by its names. It is used as it is, and nothing of it is written again here.
