# Concepts: the source of the code

Designed from `requirements.md`, then built; this says the code as it is. Six namespaces, each a module of the
crate: `repository`, `root`, `module`, `runtime`, `languages`, `code`. Where the code departs from the first design,
the entry says so and why. What the first design put in `path`, `syntax`, `package` and `language` is not here: a
path is the text `/` joins (`word::path` reads it), a tree is `lang::Unit`, a package and its reader are
`packaging`'s, and a definition, its grammars, its globs and its parser are `lang`'s.

## 1. The concepts

Each entry gives what it is, what it alone answers for, what it holds, what it can be asked, and what it needs.

### Primitive values

- **`module::Sha256`**: 32 bytes. *Alone:* hashing (`sha2`), and reading and writing 64 hex digits. *Asked:*
  `of(bytes)`, `parse` (`FromStr`; a text that is not 64 hex digits is refused, so a malformed one is never kept),
  `Display` in lowercase hex.
- **`module::Address`**: an `https://` URL. *Alone:* the network. *Asked:* `parse` (anything else is refused),
  `fetch()` (a minute at most, 64 MiB at most), `load(sha256, cache)`: what the cache keeps as it, or fetched,
  kept, and refused when it is no longer that: `<address> changed: expected sha256 <a>, found <b>`.
- **`module::Location`**: where a module is, as written: `File(path)` from the root or from `/`, or `Address`.
  *Asked:* `From<&str>` (a text starting with `https://` is an address), `beside(text)`: an address or an absolute
  path as it is, any other path joined as text to the directory this one is in (beside an address, an address),
  `Display` as written. *Departs:* a file keeps its written path and is read under the root when loaded, so
  errors name it as written; there is no `Embedded` (see Decided).
- **`root::Excerpt`**: some whole lines of a text, the number of the first and each line. *Asked:* `Display`
  (each line after its number and a tab), `text()` (the lines alone). *Departs:* the design's `Line`s; the text
  without numbers stays, because the index searches with it (`Subject::like`). The span asked for is a
  `lang::Lines`; `first` 0 is 1, past the end gives what there is, and a last before the first gives none.
- **`repository::Entry`**: one listed path: `File(path)` or `Repository(path)`, shown as `inner/`. *Asked:*
  `file()`, the path of a file and none of a repository.
- **`code::Mark`** (private): what marks a directory as installed: a name or any (`*`), and a file in it or none.
  Only the file looks at the disk, because Git may ignore it. It is the design's `Marker`, parsed once per read.

### Entities

- **`repository::Repository`**: a Git working tree. *Alone:* what Git tracks, would add, and where the top is.
  *Holds:* Git's handle and the top, links resolved. *Asked:* `open(directory)` (none, or bare: an error),
  `top()`, `files(directory) -> Files`. *Needs:* Git.
- **`root::Root`**: the directory the asker's paths are said from. *Alone:* what a said path is, and reading a file
  under it. *Holds:* `directory` and `here`, both paths of the disk. *Asked:* `find(here, is)` (the nearest one up,
  within the working tree's top, or none), `path(said)` (`.` and `..` taken as written; refused when it is not
  inside, or not UTF-8), `existing(said)`, `read(path)` (the one way a file under it is read; the error names the
  path), `text(path)` (refused when not UTF-8), `lines(path, Lines) -> Excerpt` (lossy). *Needs:* `Repository`.
- **`module::Cache`**: the directory this program keeps what it fetches in, by SHA-256 (with `cacache`); others
  keep in it too (the index's `indexes/`). *Asked:* `locate()` (`XDG_CACHE_HOME` when set and absolute, else
  `$HOME/.cache`, then `opentyped/linter`; neither is an error), `directory()`, `has(sha256)`, `get(sha256)` (no
  network: missing or damaged is an error), `keep(bytes) -> Sha256`. *Departs:* the design's `Cache` and `Store`
  are one: `store::Store` is the index's database, and one word for two things would mislead; the directory and
  what is kept in it by SHA-256 are what every caller is given together.
- **`module::Pin`**: a module with what it must be: `File { path, sha256: Option }` or `Address { address, sha256 }`,
  so an address without a SHA-256 cannot be. *Asked:* `new(location, sha256)` (none for an unpinned address),
  `load(root, cache)`: a file through `Root::read`, refused when a given SHA-256 is not it (`<path> is not <a>, but
  <b>`); an address through `Address::load`. *Departs:* `load` gives the bytes, with no `Module` type around them:
  no caller asks for the SHA-256 it was checked against.
- **`module::PinMap`**: the SHA-256 of each address, as a lock says. *Asked:* `pin(location)`: a file unpinned, an
  address as locked, else `<address> is not locked`. Made `FromIterator<(Address, Sha256)>` by `arch`.
- **`runtime::start() -> Engine`**: the program's one WebAssembly runtime (`runtime::Engine` is wasmtime's). It
  keeps what it compiles in wasmtime's own cache. *Departs:* no `Runtime` type that would only hold the engine;
  compiled modules are not kept under `Cache` (see Decided).
- **`languages::Builtins`**: the definitions the program was built with, each with its `Location` (a path of the
  build). *Asked:* `read()`, `taking(files)` (those some file is in), `fingerprint() -> Sha256` over their bytes.
- **`languages::Languages`**: the languages of one reading, in order, the packs of those with packages, and the
  runtime they were loaded in. *Alone:* refusing two of one name, naming the second's location; which one reads a
  path (the first). *Asked:* `load(definitions, root, cache, runtime)`, `reading(path)`, `iter()` and
  `IntoIterator`. Each grammar and pack a definition names is a `Pin` at `location.beside(module)`; one at an
  address without a SHA-256 is refused (`<definition> gives no sha256 of <module>`). *Departs:* it keeps the
  runtime, because the parsers that read with its grammars must run in the one they were compiled in.
- **`code::File`**: one file as read: its path, its language or none, whether it is test code, and its `lang::Unit`.
  *Asked:* `read(path, test, language, root, parser)` (a symbolic link is broken at line 0, with no language),
  `unread(path, test, packages)` (nothing, but a manifest is one node of kind file named as its package says).
- **`code::Code`**: what reading found: `files` in the order given, the `packaging::Project` its manifests make, the
  languages, and the entries `left_out`. *Asked:* `read(root, languages, selection, tests)`,
  `builtin(root, entries, cache, runtime)`.

### Collections, maps and relations

- **`repository::Files`**: `all` and `untracked`, entries each once, sorted by their shown paths. A tracked file
  gone from disk, a path not UTF-8, and submodules are not listed; a link to a directory is a file.
- **`code::Selection`**: `read` (files, in order) and `left_out` (entries, in order). *Asked:* `split(entries,
  leaves)`; a repository entry is always left out.
- **`code::Suite`**: the test code among the files: what the asker says (a predicate), the languages' test globs,
  and the directories that hold a manifest any language names. *Asked:* `find(said, languages, files)`,
  `contains(path)`: said, or a glob matches the path from its nearest manifest directory (the root where none).
  *Departs:* the design's `Tests`; `tests.rs` reads as a module's unit tests, so the file and type are `suite`.
- **`code::Installation`**: a directory of installed code with how many of the given paths are in it; a
  `Vec` of them in path order. *Asked:* `find(root, paths, languages)` (one inside another is not told again:
  sorted, an outer directory comes first), `holds(path)`. *Departs:* the design's `InstalledDirectory`.

### Processes

- **`Address::fetch`** is the only part that uses the network.

## 2. How the smaller make the larger

```
Code
├── File ── path, language, test?, lang::Unit
├── packaging::Project
├── languages
└── left out ── Entry
Code.read ← Selection ── Entry;  Languages ── lang::Language, packaging::Pack, runtime;  Suite;  Root
Code.builtin ← Builtins ── Location;  Installation ── Mark;  Cache;  runtime
Languages.load ── Location.beside ── Pin.load ── Root.read | Address.load ── Cache
Root ── Repository (top);  Excerpt ── lang::Lines
Repository ── Files ── Entry
PinMap ── Address → Sha256
```

## 3. The order

| Layer | Namespace | Uses |
|---|---|---|
| 0 | `repository` (Repository, Files, Entry); `runtime` (start, Engine) | Git, wasmtime |
| 1 | `root` (Root, Excerpt) | 0 |
| 2 | `module` (Sha256, Address, Location, Pin, PinMap, Cache) | 1, network, environment |
| 3 | `languages` (Languages, Builtins) | 0–2, `lang`, `packaging` |
| 4 | `code` (Code, File, Selection, Suite, Installation, Mark) | 0–3 |

Every edge points down. Where one could have gone round, it was decided so:

- **Root and Repository.** The root search stops at the working tree's top; listing files needs no root.
- **Module and Root.** The first design put `module` below `root`, with a file location made absolute. Here a file
  module is read through `Root::read`, the one way a file under the root is read, so `module` is above `root`.
- **Cache and Address.** `Cache` keeps and gives without the network; `Address::load` asks the cache first.
- **Languages and Code.** `Suite` finds manifest directories by the names definitions give, among the paths; it
  does not wait for the packages, which `Code.read` reads.
- **Selection and Installation.** A selection is split by any `Entry -> bool`; installations know nothing of it.

## 4. The main flows

```
Repository.open(directory).files(directory):           -- requirement 1
  for each status of Git (untracked too, unmodified too, no submodules):
    Entry.listed: below the directory, UTF-8, on disk; a directory there is a repository
  sort by shown path, each once

Root.find(here, is):                                    -- requirement 2
  here ← canonical(here)                                -- none: an error naming it
  top  ← Repository.open(here).top(), if any
  the first of here and above, inside top, that is; with here

root.path(said): here joined with said, `.` dropped, `..` back a part; inside directory, UTF-8
root.lines(path, lines): Excerpt of root.read(path), lossy

pin.load(root, cache):                                  -- requirement 5
  File { path, sha }:    bytes ← root.read(path); if sha: Sha256.of(bytes) = sha, or refused
  Address { a, sha }:    cache.get(sha), else bytes ← a.fetch(); found ← cache.keep(bytes); found = sha, or refused

arch's pin of a spec (the SHA-256 an address has now): cache.keep(address.fetch())

Languages.load(definitions, root, cache, runtime):
  for (location, definition) in order:
    a language of that name already: refused, naming location
    lang::Language.new(runtime, definition, each grammar: Pin(location.beside(module), sha).load(root, cache))
    its pack, if it names one, the same way

Code.builtin(root, entries, cache, runtime):            -- requirement 3, given only the paths
  entries ← the files
  languages ← Languages.load(Builtins.read().taking(files), root, cache, runtime)
  installed ← Installation.find(root, files, languages)
  Code.read(root, languages, Selection.split(entries, in some installed), nothing said)

Code.read(root, languages, selection, tests):           -- requirement 3
  project ← packaging::Project.read(the files read, languages' packs)
  suite   ← Suite.find(tests, languages, the files read)
  each file read, on every core, one parser per thread:
    language ← languages.reading(path)
    File.read(path, suite.contains(path), language, root, parser), or File.unread(path, …, project.packages)
  the first error in path order, else Code(files, project, languages, selection.left_out)
```

Requirement 4 is `Installation::find` with the asker's languages; requirement 6 is `Cache::locate`.

## 5. Kinds

- **`Location`: `File`, `Address`**, and **`Pin`** the same two, each holding what it needs.
- **`Entry`: `File`, `Repository`.** A repository entry is never read.
- **The two ways of asking for code:** given (`Code::read`: the asker's languages, what to leave out, and what else
  is test code) and built in (`Code::builtin`: only the paths). Both end in `Code::read`.
- **What is in a file** is `lang::Unit`: parsed, broken at a line, or empty.
- **Failures** are `anyhow` errors that name what they are about (the path, the address, the location as written,
  the name); only those of `Code::read` are ordered, by path. *Departs:* no failure is a type of its own: no
  caller tells them apart.

## Decided

- Built-in definitions are in the program (`include_dir!`), each at the path it had when built; what they name
  is had as any module is: a grammar from its address through the cache, a pack's reader from the build's
  path. The first design had them all embedded; today's answer stays.
- The runtime keeps what it compiles in wasmtime's own cache, not under `Cache`: today's answer stays.
- A module's file path is joined to the root, or taken as it is when absolute.
- A said path that is absolute is taken as it is, and must be inside the root. `..` is followed back a part even
  where that climbs out and back in: `a/../../<root's name>/x` is `x`. `word::path::along` would refuse it.
- In the built-in way, a repository inside is dropped before reading, and is not among what was left out.
- A symbolic link in a language is broken at line 0 and has no language; one in none is like any file of none.
- A SHA-256 is read in either case of hex: a file pinned in capitals is the same as in small letters.
- `Code::read` takes the asker's test code as a predicate; `Selection::split` takes what to leave out as one.
- Two languages that take one extension: the first named reads it (`Languages::reading`).
- There is no fixpoint. Every search walks up a finite path, or once over the paths given.
