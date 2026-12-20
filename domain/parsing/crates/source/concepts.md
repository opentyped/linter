# Concepts: the source of the code

Designed from `requirements.md`, then built; this says the code as it is. Each namespace is a module of the crate:
`repository`, `root`, `excerpt`, `languages`, `code`. Their types are named at the crate's root (`source::Root`).
Where the code departs from the first design, the entry says so and why. What the first design put in `path`,
`syntax`, `package` and `language` is not here: a path is the text `/` joins (relative-path reads it), a tree is
`lang::Unit`, a package and its reader are `packaging`'s, and a definition, its grammars, its globs and its parser
are `lang`'s. What it put in `module` is in two crates of parsing of their own, as their subject is not the code
read: a SHA-256 is `hash`'s, an address and the cache `download`'s (`download::Cache`), and where a module is, what it must
be, and the runtime are `wasm`'s (`wasm::module::Pin`, `wasm::runtime::start`).

## 1. The concepts

Each entry gives what it is, what it alone answers for, what it holds, what it can be asked, and what it needs.

### Primitive values

- **`Excerpt`**: some whole lines of a text, the number of the first and each line. *Asked:* `Display` (each line
  after its number and a tab), `text()` (the lines alone, which the `like` tool searches with). *Departs:* the
  design's `Line`s. The span asked for is a `position::Lines`; `first` 0 is 1, past the end gives what there is,
  and a last before the first gives none rather than a panic. It is the crate's, not the root's: the root only reads the
  file it is cut from.
- **`Entry`**: one listed path: `File(path)` or `Repository(path)`, shown as `inner/`. *Asked:* `file()`, the path
  of a file and none of a repository.
- **`installation::Mark`** (private): what marks a directory as installed, as a definition writes it: `Name(name)`
  (`node_modules`), or `File { name, file }`, a file in a directory of that name, or of any where the name is `*`
  (`*/pyvenv.cfg`). Only the file looks at the disk, because Git may ignore it. It is the design's `Marker`, parsed
  once per search.

### Entities

- **`Repository`**: a Git working tree. *Alone:* what Git tracks, would add, and where the top is. *Holds:* Git's
  handle and the top, links resolved. *Asked:* `open(directory)` (none, or bare: an error), `top()`,
  `entries(directory) -> Entries`. *Needs:* Git.
- **`Root`**: the directory the asker's paths are said from. *Alone:* what a said path is, and reading a file under
  it. *Holds:* `directory` and `here`, both paths of the disk. *Asked:* `nearest(here, is)` (the nearest one up,
  within the working tree's top, or none), `path(said)` (`.` and `..` taken as written; refused when it is not
  inside, or not UTF-8), `existing(said)`, `read(path)` (the one way the code read is read under it; the error
  names the path), `text(path)` (refused when not UTF-8), `lines(path, Lines) -> Excerpt` (lossy). *Needs:*
  `Repository`. A module under it is read by `wasm`, from its `directory`: `wasm` is below this crate.
- **`Languages`**: the languages of one reading, in order, and the packs of those with packages. *Alone:* refusing
  two of one name, naming the second's location; which one reads a path (the first); which definitions the program
  was built with. *Asked:* `load(definitions, root, cache, runtime)`, `builtin(entries, root, cache, runtime)` (the
  built-in definitions some file of the entries is in, each at the path its file had when built, loaded as `load`
  does), `fingerprint() -> hash::Sha256` (over the built-in definitions' bytes, each told apart from the next by
  `Sha256::of_parts`: it changes whenever one does), `reading(path)`, `iter()` and `IntoIterator`. Each grammar and pack a definition names is a `wasm::module::Pin`
  at `location.beside(module)`, loaded from the root's directory or the `download::Cache`; one at an address
  without a SHA-256 is refused (`<definition> gives no sha256 of <module>`). The definitions are given each with
  its `wasm::module::Location`. *Departs:* the design's `Builtins` is no type: it only carried the definitions from
  reading them to picking them, and `Languages::builtin` does both. The runtime is not kept: who loads the
  languages passes the same one to `Code::read`.
- **`File`**: one file as read: its path, its language or none, whether it is test code, and its `lang::Unit`.
  *Asked:* `read(path, test, language, root, parser)` (a symbolic link is broken at line 0, with no language),
  `unread(path, test, packages)` (nothing, but a manifest is one node of kind file named as its package says).
- **`Code`**: what reading found: `files` in the order given, the `packaging::Project` its manifests make, the
  languages, and the entries `left_out`. *Asked:* `read(root, languages, selection, tests, runtime)`, the one way
  code is read.

### Collections, maps and relations

- **`Entries`**: `all` and `untracked`, entries each once, sorted by their shown paths. A tracked file gone from
  disk, a path not UTF-8, and submodules are not listed; a link to a directory is a file.
- **`Selection`**: `read` (files, in order) and `left_out` (entries, in order). *Asked:* `split(entries, left_out)`,
  where a repository entry is always left out; `written(entries, root, languages)`: the files, with those in an
  installation the languages mark left out, and a repository inside dropped.
- **`Suite`**: the test code among the files: what the asker `named` (a predicate), the languages' test globs, and
  the directories that hold a manifest any language names. *Asked:* `of(named, languages, files)`, `contains(path)`:
  named, or a glob matches the path from its nearest manifest directory (the root, the empty directory, where none).
  *Departs:* the design's `Tests`; `tests.rs` reads as a module's unit tests, so the file and type are `suite`.
- **`Installation`**: a directory of installed code with how many of the given paths are in it; a `Vec` of them in
  path order. *Asked:* `find(root, paths, languages)` (one inside another is not told again: sorted, an outer
  directory comes first), `holds(path)`. *Departs:* the design's `InstalledDirectory`.

### Processes

- Nothing here opens the network: what a definition names at an address is had through `wasm` and `download`.

## 2. How the smaller make the larger

```
Code
├── File ── path, language, test?, lang::Unit
├── packaging::Project
├── languages
└── left out ── Entry
Code.read ← Selection ── Entry;  Languages ── lang::Language, packaging::Pack;  Suite;  Root;  runtime
Selection.written ← Installation ── Mark;  Languages
Languages.builtin ── the built-in definitions, each at its wasm::module::Location;  Languages.load
Languages.load ── Location.beside ── wasm::module::Pin.load(root.directory, download::Cache)
Root ── Repository (top);  Excerpt ── position::Lines
Repository ── Entries ── Entry
```

## 3. The order

| Layer | Namespace | Uses |
|---|---|---|
| 0 | `repository` (Repository, Entries, Entry); `excerpt` | Git, `position` |
| 1 | `root` (Root) | 0 |
| 2 | `languages` (Languages) | 0–1, `lang`, `packaging`, `wasm`, `download`, `hash` |
| 3 | `code` (Code, File, Selection, Suite, Installation, Mark) | 0–2, `wasm::runtime` |

Every edge points down, and out of the crate to `download`, `hash` and `wasm`, which know nothing of it. Where an edge could
have gone round, it was decided so:

- **Root and Repository.** The root search stops at the working tree's top; listing entries needs no root.
- **Module and Root.** The first design put modules below `root`, with a file location made absolute; then a file
  module was read through `Root::read`, so the modules were above `root`. A module's subject is not the code read,
  so it is in the crate `wasm`, below this one: `Pin::load` takes the root's directory, as `packaging::Listing` does,
  and reads the file itself.
- **Languages and Code.** `Suite` finds manifest directories by the names definitions give, among the paths; it
  does not wait for the packages, which `Code.read` reads.
- **Selection and Installation.** `Selection::split` takes any `Entry -> bool`; `Selection::written` finds the
  installations, and installations know nothing of a selection.

## 4. The main flows

```
Repository.open(directory).entries(directory):         -- requirement 1
  for each status of Git (untracked too, unmodified too, no submodules):
    Entry.listed: below the directory, UTF-8, on disk; a directory there is a repository
  sort by shown path, each once

Root.nearest(here, is):                                 -- requirement 2
  here ← canonical(here)                                -- none: an error naming it
  top  ← Repository.open(here).top(), if any
  the first of here and above, inside top, that is; with here

root.path(said): here joined with said, `.` dropped, `..` back a part; inside directory, UTF-8
root.lines(path, lines): Excerpt of root.read(path), lossy

Languages.load(definitions, root, cache, runtime):      -- requirement 5
  for (location, definition) in order:
    a language of that name already: refused, naming location
    lang::Language.new(runtime, definition,
      each grammar: wasm::module::Pin(location.beside(module), sha).load(root.directory, cache))
    its pack, if it names one, the same way

Languages.builtin(entries, root, cache, runtime):
  every built-in definition, read (one that does not read: refused, naming its file)
  those some file of entries is in;  Languages.load of them

Selection.written(entries, root, languages):
  files ← the files of entries                         -- a repository inside is dropped
  installed ← Installation.find(root, files, languages)
  read: the files in none of installed;  left out: the others, in order

Code.read(root, languages, selection, tests, runtime):  -- requirement 3
  project ← packaging::Project.read(the files read, languages' packs)
  suite   ← Suite.of(tests, languages, the files read)
  each file read, on every core, one parser per thread, made in runtime:
    language ← languages.reading(path)
    File.read(path, suite.contains(path), language, root, parser), or File.unread(path, …, project.packages)
  the first error in path order, else Code(files, project, languages, selection.left_out)

given only the paths (the index, the graph's tests):    -- requirement 3
  languages ← Languages.builtin(entries, …)
  Code.read(root, languages, Selection.written(entries, root, languages), none named, runtime)
```

Requirement 4 is `Installation::find` with the asker's languages.

## 5. Kinds

- **`Entry`: `File`, `Repository`.** A repository entry is never read.
- **`Mark`: `Name`, `File`.** A mark of neither a name nor a file cannot be written.
- **The two ways of asking for code:** given (the asker's languages, `Selection::split` by what to leave out, and
  what else is test code) and built in (`Languages::builtin`, `Selection::written`, and nothing said of tests). Both
  end in `Code::read`.
- **What is in a file** is `lang::Unit`: parsed, broken at a line, or empty.
- **Failures** are `anyhow` errors that name what they are about (the path, the location as written, the name);
  only those of `Code::read` are ordered, by path. *Departs:* no failure is a type of its own: no caller tells them
  apart.

## Decided

- Built-in definitions are in the program (`include_dir!`), each at the path it had when built; what they name is
  had as any module is: a grammar from its address through the cache, a pack's reader from the build's path. The
  first design had them all embedded; today's answer stays.
- The runtime is passed to `Languages::load` and to `Code::read`, not kept in `Languages`: a parser must be made in
  the runtime its grammars were loaded in, and who loads the languages keeps them one.
- A SHA-256 is the package `hash`'s, an address and the cache the crate `download`'s, and a module's location, its
  pin and the runtime the crate `wasm`'s: their subjects are digests, what is fetched and what reads code, not the
  code read. `download` is the
  one place that asks the network or keeps in the cache (`arch/arch.spec` confines `ureq` and `cacache` to it).
- A said path that is absolute is taken as it is, and must be inside the root. `..` is followed back a part even
  where that climbs out and back in: `a/../../<root's name>/x` is `x`. relative-path's `join_normalized` would keep
  its `..`.
- In the built-in way, a repository inside is dropped before reading, and is not among what was left out.
- A symbolic link in a language is broken at line 0 and has no language; one in none is like any file of none.
- `Code::read` takes the asker's test code as a predicate; `Selection::split` takes what to leave out as one.
- Two languages that take one extension: the first named reads it (`Languages::reading`).
- A mark that is `*` alone is a directory of that name, not every directory: the requirements give no such mark,
  and no definition writes one.
- `Languages` has `iter()` beside `IntoIterator for &Languages`, as the standard library's lists do: clippy asks
  for both, and `into_iter` is `iter`, so there is one way to walk them.
- There is no fixpoint. Every search walks up a finite path, or once over the paths given.
