# Concepts: the source of the code

Designed from `requirements.md` alone. Nine namespaces, each a layer or part of one: `path`, `syntax`,
`repository`, `root`, `module`, `runtime`, `package`, `language`, `code`.

## 1. The concepts

Each entry gives what it is, what it alone answers for, what it holds, what it can be asked, and what it needs.

### Primitive values

- **`path::Path`**: a relative path with `/`, in UTF-8, with no `.` and no `..`. The empty path is the place it is
  said from. *Alone:* lexical joining, which is why `../lib/pay.rs` from `app/` is `lib/pay.rs`. *Holds:* its
  segments. *Asked:* `parse(text) -> Path | Leaves | NotUtf8`, `join(said) -> Path | Leaves`, `parent`,
  `ancestors` (the directories that hold it, outermost first, without the empty path), `name`, `extension` (what
  comes after the last dot of the name, or none), `from(directory: Path) -> Option<Path>`. *Needs:* nothing.
- **`path::AbsolutePath`**: a path from `/` on this machine, taken as written. *Holds:* its text. *Asked:*
  `join(text) -> AbsolutePath` (lexical; an absolute text replaces it), `parent`, `read() -> bytes |
  Unreadable(it, why)`, `is_link`, `exists`. *Needs:* nothing.
- **`path::Directory`**: a directory that exists, its links resolved. *Holds:* its `AbsolutePath`. *Asked:*
  `real(AbsolutePath) -> Directory | Missing(it)`, `parent -> Option<Directory>` (none at `/`),
  `join(Path) -> AbsolutePath`, `from(ancestor: Directory) -> Option<Path>`. *Needs:* `Path`, `AbsolutePath`.
- **`syntax::Tree`**, **`syntax::Node`**: what a grammar finds in a file. A node holds its kind, its name, its lines
  and its children. *Asked:* `Tree.file(name, line count)`, one node of kind `file` over every line. This package
  builds trees and passes them on; it does not interpret them: the index does.
- **`module::Sha256`**: 32 bytes. *Alone:* hashing, and parsing 64 hex digits. *Asked:* `of(bytes)`,
  `parse(text) -> Sha256 | Malformed(text)`, `hex`. A malformed one cannot exist, so it is never kept.
- **`module::Address`**: an `https://` URL. *Asked:* `parse(text)`, `beside(relative) -> Address`.
- **`root::Span`**: the lines `from..to` asked for. `from` 0 counts as 1. *Asked:* `clamp(line count)`.
- **`root::Line`**: a line's number and its text. It is shown as the number, a tab, then the text.
- **`language::Glob`**: a test pattern. `*` and `?` stay within one segment; `**` spans segments. *Asked:*
  `parse(text) -> Glob | Malformed`, `matches(Path)`.
- **`language::Marker`**: what marks a directory as installed: `Named(name)`, or `Holding(parent: Any |
  Named(name), file)`. *Asked:* `marks(directory: Path, root) -> bool`. Only `Holding` looks at the disk, because
  Git may ignore the file. *Needs:* `Path`, `Root`.

### Entities

- **`repository::Repository`**: a Git working tree. *Alone:* what Git tracks, what Git would add, and where the
  tree's top is. *Holds:* its top. *Asked:* `open(Directory) -> Repository | Bare(it) | NotInOne(it)`,
  `top() -> Directory`, `entries(from: Directory) -> Entries` (sorted bytewise, each once), `added(from:
  Directory) -> Entries` (those of `entries` Git would add). *Needs:* `Directory`, `Path`, Git.
- **`repository::Entry`**: one listed path: `File(Path)` or `Repository(Path)`, the latter shown as `inner/`.
  *Asked:* `parse(text) -> Entry | Refused(text, Leaves | NotUtf8)`; a text ending in `/` is a repository.
- **`root::Root`**: the directory that the asker's paths are said from. *Alone:* what a said path is. *Holds:* the
  `Directory` and `here: Path`, where the asker is. *Asked:* `find(here: AbsolutePath, says: Directory -> bool) ->
  Option<Root> | Missing`, `path(said) -> Path | Refused(said, Leaves | NotUtf8)`, `existing(said) -> Path |
  Refused(said, Absent)`, `content(Path) -> Content | Unreadable(path, why)`, `is_link(Path)`, `exists(Path)`.
  *Needs:* `Directory`, `Path`, `Repository`, because the search stops at the top of a working tree.
- **`root::Content`**: the bytes of one file of a root. *Alone:* how its text is decoded. *Holds:* its `Path` and
  bytes. *Asked:* `bytes`, `text() -> String | NotUtf8(path)`, `lossy()`, `lines(Span) -> [Line]` (lossy; what is
  past the end is absent). *Needs:* `Path`, `Span`, `Line`.
- **`module::Cache`**: the directory this program keeps what it fetches and compiles in, shared with others.
  *Asked:* `locate(environment) -> Cache | NoPlace(XDG_CACHE_HOME, HOME)`, `directory`. It is `$XDG_CACHE_HOME`
  when set and absolute, else `$HOME/.cache`, then `/opentyped/linter`. *Needs:* `AbsolutePath`.
- **`module::Store`**: content kept under its SHA-256, at `<cache>/sha256/<hex>`. *Alone:* that each content is
  kept once. *Asked:* `get(Sha256) -> Kept(bytes) | Missing | Damaged`, `has(Sha256)` (kept and not damaged),
  `keep(bytes) -> Sha256`. A write goes to a temporary file and is then renamed, because others keep there too.
  *Needs:* `Cache`, `Sha256`.
- **`module::Bundle`**: the modules built into the program, by name, in order. *Alone:* the fingerprint, the
  SHA-256 over each module's name and bytes, length-prefixed, in order; it changes whenever a built-in definition
  or anything it names does. *Asked:* `get(name) -> bytes | Absent(name)`, `fingerprint() -> Sha256`. *Needs:*
  `Sha256`.
- **`module::Location`**: where a module is: `File(AbsolutePath)`, `Address`, or `Embedded(name)` in the
  `Bundle`. It is shown as the text it was written as. *Alone:* `beside(text)`: an absolute path or an address is
  taken as it is; otherwise the result is a location of the same kind next to this one. *Asked:* `parse(text, root:
  Directory)`: text that starts with `https://` is an address; any other is a file, joined to the root's directory.
  *Needs:* `AbsolutePath`, `Directory`, `Address`.
- **`module::Pin`**: a location with the SHA-256 it must have. *Alone:* checking what is loaded. *Holds:* the
  `Location` and `Option<Sha256>`. An address without a SHA-256 cannot be built: `new(location, sha) -> Pin |
  Unpinned(address)`. *Asked:* `load(store) -> Module | Mismatch(location, given, found) | Changed(address,
  expected, found) | Fetch(address, why) | Unreadable(location, why)`. *Needs:* `Location`, `Sha256`, `Store`,
  `Bundle`, `fetch`.
- **`module::PinMap`**: the SHA-256 of each address, as a spec's lock says. *Asked:* `pin(Address) -> Pin |
  Unlocked(address)`. *Needs:* `Pin`.
- **`module::Module`**: bytes that were checked, with their SHA-256. *Asked:* `bytes`, `sha`.
- **`runtime::Runtime`**: the program's one WebAssembly engine. *Alone:* compiling. It keeps what it compiles at
  `<cache>/compiled/`, under the module's SHA-256 and the engine's version, written as the store writes, so each
  module is compiled once. *Asked:* `start(Cache) -> Runtime | NotStarted(why)`, `compile(Module) -> Compiled`.
  *Needs:* `Cache`, `Module`.
- **`runtime::Compiled`**: a module the runtime compiled, ready to run.
- **`package::Package`**: one package as its manifest declares it. *Holds:* its name (empty when the manifest names
  none), the manifest's `Path`, and the names of its dependencies.
- **`package::Reader`**: a compiled module that reads one kind of manifest. *Asked:* `read(Path, bytes) -> Package
  | Refused(why)`. *Needs:* `Compiled`, `Path`.
- **`language::Grammar`**: one grammar as a definition names it: the extensions it takes and its `Pin`.
- **`language::Definition`**: a language as its definition file writes it. *Holds:* its name, its `Location`, its
  `Grammar`s, its manifest file names, an optional reader `Pin`, its test `Glob`s, and its `Marker`s. Every module
  it names is a `Pin` at `location.beside(text)`. *Asked:* `read(Module, at: Location) -> Definition |
  NotADefinition(at, why)`, `takes(extension)`. *Needs:* `Pin`, `Grammar`, `Glob`, `Marker`.
- **`language::Builtins`**: the definitions the program was built with, in order. *Holds:* their names in the
  `Bundle`. *Asked:* `definitions(bundle) -> [Definition]`, `taking(extensions) -> [Definition]`, `markers`.
  *Needs:* `Bundle`, `Definition`.
- **`language::Parser`**: a compiled grammar. *Asked:* `parse(name, text) -> Tree | Unreadable(why)`. *Needs:*
  `Compiled`, `Tree`.
- **`language::Language`**: a definition with its modules loaded. *Alone:* which parser reads an extension (the
  first grammar that takes it). *Holds:* the `Definition`, its `Parser`s by extension, and an optional `Reader`.
  *Asked:* `load(Definition, store, runtime)`, `name`, `parser(extension)`, `reader()`, `is_manifest(name)`,
  `tests`, `markers`. *Needs:* `Definition`, `Pin`, `Runtime`, `Parser`, `Reader`.

### Collections, maps and relations

- **`repository::Entries`**: a list of `Entry`, in the order made. *Asked:* `parse(texts)`, `files`,
  `repositories`.
- **`language::Languages`**: the languages of one reading, in the order named. *Alone:* refusing two languages with
  one name, naming the second. *Asked:* `load(definitions, store, runtime) -> Languages | Duplicate(name, at)`,
  `find_by_extension` (the first named wins), `find_reader(file name)` (the first named that lists it as a manifest
  wins), `is_manifest(name)`, `globs`, `markers`, `names`. *Needs:* `Language`.
- **`package::Packages`**: packages in the order of their manifests. *Asked:* `find_by_name`.
- **`code::InstalledDirectory`**: one installed directory with how many of the given paths it holds.
  **`code::InstalledDirectories`**: a list of these in path order. *Asked:* `find(paths, markers, root)`,
  `contains(Path)`. *Needs:* `Path`, `Marker`, `Root`.
- **`code::Tests`**: the test code among the paths. *Holds:* the paths the asker said, the globs of the languages,
  and the directories that hold a manifest. *Asked:* `new(said, languages, paths)`, `contains(Path)`. *Needs:*
  `Path`, `Glob`, `Languages`.
- **`code::Selection`**: the given entries, divided into those read and those left out. *Holds:* the files to read
  and the entries left out, each in the order given. *Asked:* `split(Entries, leaves: Path -> bool)`; a repository
  entry is always left out. *Needs:* `Entries`.
- **`code::File`**: one file as read. *Holds:* its path, its language's name or none, whether it is test code, and
  its `Syntax`: `Tree`, `Broken(line, why)`, or `Nothing`. **`code::Files`**: a list of these in the given order,
  with `get_by_path`.
- **`code::Code`**: what reading the selected files found. *Holds:* `Files`, `Packages`, the names of the
  languages, and the entries left out. *Asked:* `read(selection, languages, tests, root) -> Code |
  Unreadable(path, why)`. *Needs:* `Selection`, `Languages`, `Tests`, `Root`, `Files`, `Packages`, `Tree`.

### Processes

- **`module::fetch(address) -> bytes | Fetch(address, TimedOut | TooLarge | Failed(why))`**: a fetch takes a minute
  at most and 64 MiB at most. It is the only part that uses the network.

## 2. How the smaller make the larger

```
Code
├── Files ── File ── Path, language name, test?, Syntax ── Tree ── Node
├── Packages ── Package ── Path
├── language names
└── left out ── Entry ── Path
Code.read ← Selection ── Entries;  Languages ── Language;  Tests ── Glob, Path;  Root
Language ── Definition ── Location, Grammar ── Pin, Glob, Marker
         ├── Parser ── Compiled ── Runtime ── Cache
         └── Reader ── Compiled
Builtins ── Bundle;  InstalledDirectories ── InstalledDirectory ── Path;  Marker
Root ── Directory, Path, Repository;  Content ── Path, Span, Line
Module ← Pin.load ── Location (File | Address | Embedded), Sha256;  Store ── Cache;  Bundle;  fetch
PinMap ── Address → Sha256
```

## 3. The order

| Layer | Namespace (each its own module) | Uses |
|---|---|---|
| 0 | `path` (Path, AbsolutePath, Directory); `syntax` (Tree, Node) | — |
| 1 | `repository` (Repository, Entry, Entries) | 0, Git |
| 2 | `root` (Root, Content, Span, Line) | 0, 1 |
| 3 | `module` (Sha256, Address, Location, Pin, PinMap, Bundle, Cache, Store, Module, fetch) | 0, network, environment |
| 4 | `runtime` (Runtime, Compiled) | 3 |
| 5 | `package` (Package, Packages, Reader) | 0, 4 |
| 6 | `language` (Glob, Marker, Grammar, Definition, Builtins, Parser, Language, Languages) | 0–5 |
| 7 | `code` (Selection, InstalledDirectory, InstalledDirectories, Tests, File, Files, Code) | 0–6 |

Every edge points down, so there is no circle. Where one could have appeared, it was decided so:

- **Root and Repository.** The root search needs the top of the working tree. Listing files does not need the
  root, because its paths are from a given directory. So `root` uses `repository`, and not the other way.
- **Module and Root.** A module's location is made absolute when it is parsed, from the root's `Directory`. So
  `module` reads files through `AbsolutePath`, and knows nothing of roots.
- **Definition and Module.** A definition is read from a module and names modules of its own. It holds only
  `Pin`s, which are values. `Module` knows nothing of definitions.
- **Bundle and Builtins.** The fingerprint is over the bundle's bytes, below any definition. `Builtins` knows
  which bundled modules are definitions; `Bundle` does not.
- **Store and Runtime.** Both keep files in one directory. They do not share the `Store`: `Cache` is the third
  concept, and both use it.
- **Tests and Packages.** The directories that tests are matched from are found by the manifest *names* in the
  definitions, among the given paths. Packages are not read for this. Otherwise `Tests` would need `Code.read`, and
  `Code.read` would need `Tests`.
- **Selection and InstalledDirectories.** A selection is split by any `Path -> bool`; installed directories are one
  such test, and know nothing of selections.

## 4. The main flows

```
files(directory):                                 -- requirement 1
  repository ← Repository.open(directory)         -- Bare, NotInOne: errors that name the directory
  return repository.entries(from: directory), repository.added(from: directory)
                                                  -- only from directory down; no submodules, nothing gone
                                                  -- from disk, nothing not UTF-8; a link to a directory is a file

Root.find(here, says):                            -- requirement 2
  here ← Directory.real(here)                     -- Missing
  top  ← Repository.open(here).top(), else "/"    -- a bare repository has no tree: the search goes to "/"
  for d from here up through top: if says(d): return Root(d, here.from(d))
  return none

root.path(said):
  if said is absolute: said ← said.from(root.directory), lexically, else Refused(said, Leaves)
  return root.here.join(said)                     -- Leaves, NotUtf8: Refused naming said
text(said):        root.content(root.existing(said)).text()
lines(said, span): root.content(root.existing(said)).lines(span)

pin.load(store):                                  -- requirement 5
  case location:
    File f:      bytes ← f.read()                                   -- Unreadable
    Embedded n:  bytes ← bundle.get(n)                              -- Absent: Unreadable
    Address a:   if store.get(sha) is Kept(b): return Module(b, sha)
                 bytes ← fetch(a); found ← Sha256.of(bytes)
                 if found ≠ sha: Changed(a, sha, found)
                 store.keep(bytes); return Module(bytes, sha)
  found ← Sha256.of(bytes)
  if sha given and found ≠ sha: Mismatch(location, sha, found)
  return Module(bytes, found)

sha now(address, store):
  bytes ← fetch(address); store.keep(bytes); return Sha256.of(bytes)

definitions of a spec(texts, root, pins: PinMap, store):
  for text in order:
    location ← Location.parse(text, root.directory)
    pin ← if Address: pins.pin(location) else: Pin.new(location, none)   -- Unlocked
    yield Definition.read(pin.load(store), location)                     -- NotADefinition

Languages.load(definitions, store, runtime):
  for definition in order:
    if a language of that name is loaded: Duplicate(definition.name, definition.location)
    add Language.load(definition, store, runtime)

Language.load(definition, store, runtime):
  parsers ← for each grammar, for each extension it takes and no earlier grammar took:
              Parser(runtime.compile(grammar.pin.load(store)))
  reader  ← Reader(runtime.compile(definition.reader.load(store))), if it names one

InstalledDirectories.find(paths, markers, root):  -- requirement 4
  for path in paths:
    for directory in path.ancestors:              -- outermost first; the root itself is never installed
      if some marker marks(directory, root): count path in directory; next path
  return in path order                            -- one inside another is never reached

Tests.new(said, languages, paths):
  manifests ← parents of the paths whose name languages.is_manifest
Tests.contains(path):
  said contains path
  or some glob of the languages matches path.from(the nearest ancestor of path in manifests, else the root)

code given(texts, leave out, said, languages, root):           -- requirement 3, first way
  entries   ← Entries.parse(texts)
  selection ← Selection.split(entries, leaves: leave out contains)
  return Code.read(selection, languages, Tests.new(said, languages, entries.files), root)

code chosen(texts, builtins, root, store, runtime):              -- requirement 3, second way
  entries   ← Entries.parse(texts)
  languages ← Languages.load(builtins.taking(extensions of entries.files), store, runtime)
  installed ← InstalledDirectories.find(entries.files, builtins.markers, root)
  selection ← Selection.split(entries, leaves: installed.contains)
  return Code.read(selection, languages, Tests.new(∅, languages, entries.files), root)

Code.read(selection, languages, tests, root):
  for path in selection.read, in order:
    language ← languages.find_by_extension(path.extension)
    reader   ← languages.find_reader(path.name)
    if root.is_link(path):
      syntax ← Broken(0, "a symbolic link") if language, else Nothing;  no package
    elif language or reader:
      content ← root.content(path)                                   -- Unreadable
      package ← reader.read(path, content.bytes), if reader           -- Refused: Unreadable
      syntax  ← language.parser(path.extension).parse(path.name, content.lossy), if language
                else Tree.file(package.name, line count of content)
    else:
      syntax ← Nothing;  no package
    add File(path, language.name, tests.contains(path), syntax);  add package
  if any failed: Unreadable of the failure whose path sorts first
  return Code(files, packages, languages.names, selection.left out)
```

## 5. Kinds

- **`Location`: `File`, `Address`, `Embedded`.** All three are parsed, resolve `beside`, and are checked against
  their SHA-256 by `Pin.load`. They differ in where the bytes come from: the disk, the store and then the network,
  or the bundle; and only an address must have a SHA-256. `Location` is their sum: adding a kind is one arm.
- **The two ways of asking for code: given, and chosen.** Both end in `Code.read` over one `Selection`, one
  `Languages` and one `Tests`. *Given* takes what to leave out, what else is test code, and the languages the asker
  loaded. *Chosen* takes only the paths, and derives the rest from the builtins. A third way is one more flow.
- **`Marker`: `Named`, `Holding`.** Both answer `marks(directory, root)`. Only `Holding` looks at the disk.
- **`Entry`: `File`, `Repository`.** Both are listed paths. A repository entry is never read.
- **`Syntax`: `Tree`, `Broken`, `Nothing`.** Each is what is in a file. A new case is one more arm the index
  matches.
- **Failures.** Each failure is a variant of the operation that fails, and names what it is about: the path, the
  address, the location as written, the name, or both variables. "No root" is `none`. Only the failures of
  `Code.read` are ordered, by path, so the same error is given each time.

## Decided

- Built-in definitions and every module they name are `Embedded` in the `Bundle`, so the built-in languages work
  with no network and no cache.
- A module's relative path is joined to the root lexically, and `..` is taken as written; an absolute one is taken
  as it is. A said path that is absolute becomes a path from the root when it is lexically inside it, and is
  refused as leaving otherwise.
- A spec's lock gives the SHA-256 of the definitions the spec names at addresses. A grammar or reader at an address
  has its SHA-256 from its definition; one without is refused.
- The SHA-256 an address has now is found by fetching it, and what is fetched is kept.
- The paths given are parsed as entries from the root; `inner/` is a repository entry, always left out, and comes
  back as left out. The set to leave out is given as exact paths.
- In the chosen way, installed code is found by the markers of every built-in language; the languages read in are
  the built-in ones that some given path, left out or not, has an extension of.
- For requirement 4 the markers are those of the languages the asker gives.
- A manifest is known by its file name, as a definition lists it; when two languages list one name, the first named
  reads it. Only a language with a reader reads a package; a manifest with no reader gives none, and holds
  `Nothing` when it is in no language.
- Every manifest that is read gives a package. A manifest in a language is still parsed in that language; only one
  of no language becomes the single node.
- A symbolic link is never read: in a language it is broken at line 0; otherwise it holds `Nothing` and gives no
  package.
- A file in no language that is not a manifest is not opened, so it cannot fail.
- A reader that refuses a manifest makes that file unreadable.
- The test directories are found among the given paths only. A path's nearest manifest directory may be its own.
- `Content.text` refuses bytes that are not UTF-8. `lines` and `Code.read` replace them.
- A bare repository is no working tree: the root search goes past it, and `files` refuses it.
- The fingerprint covers every bundled module, not only the definitions, so a built-in grammar that changes changes
  it too.
- There is no fixpoint. Every search walks up a finite path, or once over the paths given.
