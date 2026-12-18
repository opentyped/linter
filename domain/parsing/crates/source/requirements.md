# Requirements: the source of the code

It finds a repository's files and the root they are seen from, reads each file in its language, and fetches and
keeps, pinned by SHA-256, the modules that read code and check it. The index, the checks, `place`, the architects
and every program ask it.

## What it is given

- A directory: where who asks is. It may be anywhere in a Git working tree, or in none.
- Git: which files the working tree tracks, which it would add, and which it ignores.
- The files on disk, as bytes, and whether each is a symbolic link.
- Language definitions: the ones the program was built with, or ones named by a spec, each as a path from the root
  or as an `https://` address. A definition names its grammars, each with a SHA-256, and may name what reads its
  packages' manifests, which files are tests, and what marks a directory as installed.
- The SHA-256 each address must have, as a lock says it.
- The environment: `XDG_CACHE_HOME` and `HOME`.
- The network, for an address whose content is not kept yet.

## What it gives back

1. **The files of a repository**: every path, from a given directory and with `/`, that Git tracks (ignored or
   not) or would add, sorted, each once; and apart, those it would add. A repository inside it is one entry,
   ending in `/`: `inner/`. The top of the working tree that a directory is in.
2. **A root**: the nearest directory, from where who asks upward, that the asker says is one (it holds
   `arch/arch.spec`, say); with where who asks. A path said from where who asks becomes one from the root; the
   same, refused when nothing is there. A file's text; its lines `from`..`to`, each numbered, and the same
   lines without their numbers, which the `like` tool searches with.
3. **The code**: each file, in the order given: its path, its language or none, whether it is test code, and what
   is in it; the packages, read from the manifests among the files read; the languages it was read in; and the
   paths that were left out. Given the paths, what to leave out and what else is test code; or given only the
   paths, which it reads in the languages it was built with.
4. **Installed directories**: each with how many of the paths are in it.
5. **Modules**: a module's bytes, from a path or an address; a definition read from one; the languages loaded from
   definitions; the SHA-256 an address has now; whether content of a SHA-256 is kept; the SHA-256 of any bytes, in
   hex; one mark that changes whenever a built-in definition does; one runtime for every module.
6. **A place to keep**: the directory where what is fetched is kept, which others may keep in too.

## The rules it keeps

**Files.** A tracked file that is gone from disk is not listed. A path that is not UTF-8 is not listed. Submodules
are not listed. A symbolic link to a directory is a file. Asked for the files of `wallet/` in a repository, the
paths are from `wallet/`, and what is outside it is not listed. A bare repository has no files; a directory in no repository has
none either: both are errors.

**The root.** The directory is taken as it really is, links resolved, and must exist. Inside a working tree, the
search stops at its top: nothing above a repository is its root. In none, it goes up to `/`. No root is none, not
an error.

**Paths.** `.` and `..` are taken as written, not through links: from `app/`, `../lib/pay.rs` is `lib/pay.rs`, and
`.` is the root itself, the empty path. A path that leaves the root, or is not UTF-8, is refused, naming it.

**Text.** A file's whole text must be UTF-8. Its lines are counted from 1; `from` 0 is 1; a range past the end
gives what there is; bytes that are not UTF-8 are replaced. Numbered, each line is given as its number, a tab,
the line.

**Installed code.** A definition's mark is a directory's name (`node_modules`), or `*` or a name, then `/` and a
file in it (`*/pyvenv.cfg`): the file is looked for on disk, because Git may ignore it. A directory that holds any
given path and carries any language's mark is installed; one inside another is not told again:
`node_modules/left/node_modules/pad` is in `node_modules`, which counts both files. They come in path order.

**Which files are read.** With only the paths given: a repository inside is left out, and so is all installed code;
the languages are the built-in ones some given path has an extension of; no path is test code but by its language.
With what to leave out given, that is left out, and comes back as left out, in order.

**A file's language** is the one whose grammars take the extension of its name, after the last dot: `pay.ts` is
`ts`. Where two languages take one extension, the one named first reads it. A file of no language has nothing in
it, but for a package's manifest: that is one node, a file named as its package says (the empty name if it says
none), so that its dependencies are named from it.

**Test code.** A path is test code when the asker says so, or when a test glob of any language matches it, said from
the nearest directory above it that holds a manifest of any language (or from the root, where none does). `*` stops
at `/`: with a manifest in `crates/wallet`, `tests/**` matches `crates/wallet/tests/pay.rs`, and `*_test.go` does
not match `a/b_test.go` from the root.

**Reading.** A symbolic link in a language is not read: it is broken at line 0, since what it leads to is read
where it is, or is not the repository's. Bytes that are not UTF-8 are replaced. A file is parsed by the grammar for
its extension, given its name. If any file cannot be read, nothing is given back, and the error is that of the
first such file in path order, naming its path: the same each time.

**Languages.** Two definitions of one name are refused, naming the second. A grammar or a package reader that is
named by a relative path is beside its definition: `languages/go.toml` with `go.wasm` is `languages/go.wasm`, from
the root; an absolute path or an address is taken as it is. Beside a definition at an address, it is at an address
too. A file that does not parse as a definition is refused, naming it.

**Modules.** A module is at an address when it starts with `https://`; otherwise it is a path from the root. A
module of a spec at an address must be locked: one that is not is refused. A file that has a SHA-256 given must have
it: `go.wasm is not <given>, but <found>`; one with none given is taken. An address with no SHA-256 given is refused.

**Fetching.** A SHA-256 is 64 hex digits, or refused. What is kept under it is given without the network. What is
not kept, or is kept damaged, is fetched again; if it is no longer what was locked, it is refused: `<address>
changed: expected sha256 <a>, found <b>`. A fetch takes a minute at most, and 64 MiB at most. What is fetched is
kept by what it is, so the same content is kept once. A malformed SHA-256 is not kept.

**The place to keep** is `opentyped/linter` in `XDG_CACHE_HOME`, when that is set and absolute, else in
`$HOME/.cache`. Neither is an error that names both.

**The runtime** keeps what it compiles on disk, so a module is compiled once, not each run. It not starting is an
error that says so.

## What is not required

- A range whose end is before its start: nobody asks for one.
- Reading in parallel, or loading a grammar once per thread: that is how, not what. Only the order of the result and
  of the error is required.
- Any address but `https://`: nobody names one.
