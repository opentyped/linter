# index: concepts

The index answers questions about the code of one repository. It keeps what it read, so answers come fast, and it
is never behind the code. This says the code as it is; where it departs from the design made from the
requirements, **Decided** says what it does and why.

Given from below, not designed here; only what is asked of them is named:

- **Git** (`source::Files`): the top of the repository around a directory; the files under it, tracked or not,
  none ignored.
- **Folder** (`source::Folder`): the root of a repository and the directory who asks is in; a path as written
  there, from the root (`path`, `existing`), and the lines of a file, numbered or not.
- **Cache** (`source::Cache`): whether it holds a blob by its SHA-256; get one, fetched where it is not there.
- **Reader** (`source::Code`, `graph`): reads files into code: declarations, uses, texts, mentions. Its version
  is `Languages::mark`.
- **Store** (`store::Store`): one file; keeps a reading of the code under a fingerprint (`is_of`, `keep`), the
  notes, and finds: `about` (words, and meaning with an `Encoder`), `files`, `declarations` (`get_named`,
  `find_called`, `find_outline`, `find_in_file`, `find_unused`, `count`), `usages`, `mentions`, `reach`
  (`find_dependents`, `find_tests`, `find_tests_calling`), `notes`. It gives `Declaration` (a file is one too),
  `Usage`, `Mention`, `Dependent`, `Note`.
- **Changes** (`notify`): what changes on disk under a directory, one by one.
- The linter's version.

## 1. The concepts

Each: what it is · what it alone answers for · holds · can be asked · needs.

### Values

- **Fingerprint**: what the code was as of one reading. · Whether to read it again. · The SHA-256 of: the linter's
  version, the Reader's, whether the model is there, and each file's path, size and time. · `of(root, files,
  meaning)`, its text. · Nothing.
- **Debounce**: when a burst of changes on disk is over. · Quiet 200 ms, at most 1 s from the first change. · The
  two durations (`CODE`). · `settle(changes)`: what else comes until then, or none when nothing says what changes
  any more. · Nothing.
- **Budget**: the room left for code in one answer. · The 24 000 of `explore`, counted in bytes. · Bytes left. ·
  `take(text) -> Code` (`Whole`, or `NoRoom` taking nothing). · Code.
- **Part** (`embedding::Part`): one of the model's three files. · Whether that file is the one meant. · Address,
  SHA-256. · `is_kept(cache)`, `fetch(cache)`. · Cache.

### Entities

- **Location**: where the index of a repository is kept, of two kinds (§5). · Which file is the index, and which
  files of the repository are its own. · Its directory. · `of(root, cache)`, `arch(root)`, `cache(root, cache)`,
  `is_claimed(directory)` (its `arch/` holds `arch.spec` or an index), `directory`, `file`, `holds(path)`,
  `prepare()` (makes the directory and a `.gitignore` of `arch.db*`, unless there is one). · Cache, Store.
- **Lock**: the right to write the index at one Location. · Only one writes at a time; the others wait. · The
  directory, locked, as `SQLite` has locks of its own on the file. · `take(location)`, given up when dropped. ·
  Location.
- **Definition** (`embedding::Definition`): the model that finds code by meaning, as `models/potion.toml` says. ·
  Whether meaning can be searched. · Name, three Parts. · `own()`, `is_kept(cache)` (all three, nothing fetched). ·
  Part, Cache.
- **Model** (`embedding::Model`): that model, read. · What a text means, as vectors (`store::Encoder`). · Its name,
  the model. · `fetch(definition, cache)` (each part not kept is fetched). · Definition.
- **Index**: the store of one repository's code, kept as the code is. · Being as the code is. · Folder, Store,
  Location, Cache, Definition, the Model once read. · Its users: `open(dir, cache)`, `init(dir, cache)`,
  `refresh() -> bool` (whether it read the code), `has_moved()`, `root()`, `store()`; the crate: `about(text, n)`,
  `has_meaning()`, `status()`. · Folder, Git, Location, Lock, Fingerprint, Definition, Model, Reader, Store.
- **Subject**: what a name stands for in an Index: a declaration, of a file or what is in one. · What notes are on
  and questions about one thing ask. · The Index, the Declaration. · `named(index, name)`, `new(index,
  declaration)`, `declaration`, `notes() -> [Remark]` (of a file: also on what is in it), `callers() ->
  Split<Caller>`, `callees() -> [Callee]`, `code()` (from its lead line, numbered; none of a file), `like(n)`,
  `detail()`, `impact(depth)`, `note(text, author)`. · Index, the answers.
- **Watcher**: a watch of a repository's files that keeps its Index as the code is. · When to bring the Index up
  to date, and whom to tell. · The Index, the Changes. · `new(index)` (watches from then on), `run(listener)`. ·
  Index, Location, Debounce.
- **Question**: what can be asked, one kind each (§5). · How each is answered. · Its arguments. · `answer(index)
  -> Answer`. · Index, Subject, Budget, the answers.

### Answers

**Answer** is what a question is answered with, of a kind each (§5); every kind gives JSON (`Serialize`) and a
text (`Display`), each kind in its file of `answer/`. Their parts:

- **Place**: a declaration in one line: `bank.py:12  pub function save(amount)`. `From<&Declaration>`.
- **Places**: Places, the first of more where more were found than asked for (`first(found, n)`); its text says
  `nothing` of none and `these are the first n: there are more`; its JSON is a list, or `{places, more}`.
- **Caller** (`bank.py:8  method pay`: who uses, where) from a Usage or a Mention; **Callee** (where what is used is
  declared, or its package or library) from a Usage, none where that is not known.
- **Split<T>** of **Item**s (Caller, **Test**: a file of tests): what is certain, then what may be by a name alone,
  without what is certain (`new`). What differs is said by `Item`: the text of none, the heading of the maybes,
  whether JSON leaves out none of them.
- **Remark**: a note as shown with what it is on: `ada on save: rounds down`, `ada: …` on a file.
- **Detail** (`show`): Place, Remarks, code, Split of Callers, Callees.
- **Exploration** (`explore`): **Excerpt**s (a path, its **Piece**s: Place, Remarks, counts of callers, **Code**:
  `Whole`, `Parts`, `NoRoom`) and **Link**s (`pay uses save at bank.py:8`).
- **Impact**: **Step**s (depth, Place; `From<&Dependent>`), and the maybes.
- **Note** (`notes`): what of, who, what, whether that is there no more. **Status**.

### Processes

- **refresh** (Index): read the code again when, and only when, the Fingerprint changed.
- **run** (Watcher): keep an Index as the code is while the disk changes, telling the listener.
- **init** (Index): fetch the Model, then open the Index in `arch/`.
- **answer** (Question): from the Index as last refreshed.

## 2. How the smaller make the larger

```
Index
├── Folder (source)
├── Location ─── Cache, Store::FILE
├── Lock ─── Location
├── Fingerprint
├── Definition ─── Part ─── Cache
├── Model ─── Definition
└── Store (store)
Subject ─── Index, Remark, Caller, Callee, Split, Detail, Impact, Step, Place
Question ─── Index, Subject, Budget, Answer
Answer ─── Places, Detail, Exploration, Split<Caller>, Callee, Impact, Split<Test>, Note, Status
Watcher ─── Index, Debounce
```

## 3. The order

| layer | concepts | needs |
|---|---|---|
| 0 | given: Git, Folder, Cache, Reader, Store, Changes, linter's version | — |
| 1 | Fingerprint, Debounce, Part, the answers (`answer/`) | 0 |
| 2 | Definition, Location, Budget | Part, Cache, Store, Code |
| 3 | Model, Lock | Definition, Location |
| 4 | Index | Folder, Git, Location, Lock, Fingerprint, Definition, Model, Reader, Store, Status |
| 5 | Subject, Watcher | Index, the answers; Debounce |
| 6 | Question (`question/`) | Index, Subject, Budget, the answers |

No circle. Where two seemed to need each other, this is how it was undone:

- A repository is found by an index in `arch/`, and an index is kept by its repository: both ask
  `Location::is_claimed`, which knows only a directory.
- Files of the code leave out the index's own: the Index asks its Location, which knows no Index.
- Whether the index moved: the Index asks `Location::of` anew.
- Watcher tells what refresh found: `refresh` says whether it read the code; the Index knows no Watcher.
- The answers know no Index: what is asked of one thing is in Subject, of several in `question/`.

Modules: `embedding` (Definition, Part, Model), `location`, `lock`, `fingerprint`, `index`, `subject`, `answer`
(a file for each kind and part), `question` (Question; `question/`: `explore`, `find`, `affected`, `notes`,
`budget`), `watcher`, `debounce`.

## 4. The main flows

```
Index.open(dir, cache):
  folder = the nearest directory from dir up to the Git top that Location.is_claimed, else that top
  return Index.of(folder, Location.of(root, cache), cache, no model yet)

Index.init(dir, cache):
  folder as above; model = Model.fetch(Definition.own(), cache)        or no index is made
  return Index.of(folder, Location.arch(root), cache, model)

Index.of(folder, location, cache, model):
  location.prepare()
  with Lock.take(location):
    if location.file is not there and Location.cache(root).file is: copy that store to location.file
    store = Store.open(location.file)
  index.refresh()

Index.refresh():
  files = Git's files of root, without those location.holds
  now = Fingerprint.of(root, files, has_meaning())
  if store.is_of(now): return false
  with Lock.take(location):                            -- the others wait here
    if store.is_of(now): return false                  -- another read it while we waited
    store.keep(Reading(now, the code read), the Model where has_meaning())
  return true

Index.has_moved():  location != Location.of(root, cache)

Subject.named(index, name):
  `::` is `.`; the text before its last `:`, or all, is a path where the asker's folder has it
  store.declarations().get_named(path:rest, or the text as it was)     -- the store tells a line from a name

Question.answer(index):
  explore(text, n):  found = index.about(text, n) or "ask in other words"
    each found: whole = under 60 lines apart, or holding none of found
    left out: what a whole one of found holds; the rest, the most first: Budget.take(code) where whole, else Parts
    by file (where the first given of it comes), each file in declaration order
    links: for each `to` of found, each use of it: the first of found that is or holds the user, and does not
      hold `to`; as `user uses to at place`, each text once, in the order of the text
  about(text, n):  Places of index.about, or "ask in other words"
  find(name, n):   store.find_called(name, n + 1): Places.first(n); none, and a `.` or `:` in it: Subject.named
  like(name, n):   index.about(its code, all), of its kind (function and method one), not it, not holding or held
  show(name):      Subject.detail()
  outline(file), files(dir = "."), unused(dir = "."): the store's, of the asker's path
  callers, callees, impact(depth = 3): the Subject's
  affected(files): Split of store.reach().find_tests, find_tests_calling
  note(name, text, by): Subject.note, `noted on` its place
  notes(dir = "."): every note under it, and whether its whole name is still declared in its file
  status(): index.status()

Watcher.new(index): watch root
Watcher.run(listener):
  if index.refresh() and not listener(): stop
  loop:
    first = the next change                            or stop: nothing says what changes any more
    more = Debounce.CODE.settle(changes)               or stop
    if one of them may be of the code (none in `.git`, none location.holds; one not said is one)
      and index.refresh() and not listener(): stop
```

## 5. Where the cases differ

**Question** — an enum: clap reads it from a command line, serde from a tool's arguments (refusing one it does
not know), schemars says each to an agent. One more: a variant, and its arm in `answer`.

| kind | arguments | answer |
|---|---|---|
| `explore` | question, `max` 12 | Exploration |
| `about` | question, `max` 12 | Places |
| `find` | name, `max` 30 | Places |
| `like` | name, `max` 12 | Places |
| `show` | name | Detail |
| `outline` | file | Places |
| `files` | `within` `.` | Paths |
| `callers` | name | Users: Split of Callers |
| `callees` | name | Uses: Callees |
| `impact` | name, `depth` 3 | Impact |
| `affected` | files | Tests: Split of Tests |
| `unused` | `within` `.` | Places |
| `note` | name, text, `by` (`me` on a command line, `an agent` from a tool) | Note: where |
| `notes` | `within` `.` | Notes |
| `status` | none | Status |

**Location** — `Arch` (`arch/` of the root) and `Cache` (`indexes/` of the cache, by the SHA-256 of the root's
path). Both `prepare` alike. Of `Cache`, no file of the repository is its own.

**Code** of a piece — `Whole(text)`, `Parts` (told by what in it was found), `NoRoom`.

**Errors** are `anyhow` errors whose text names what they are about: no Git repository, nothing or several called
so (the store's), no such path, nothing declared in a file, nothing about a question, nothing like it, nothing to
note, a model that cannot be fetched.

## Decided

Where the design made from the requirements says otherwise, the code keeps what it did, so that every answer is
as it was; or the design is not built, for the reason given.

- The design's own views (Files, Sources, Symbols, Uses, Notes, Ranking, Name, Target) are the store's
  collections and values, used as they are: a view that only passed calls on would be one more thing to read. A
  name is parsed by the store (`get_named`), and ranking is the store's fusion (k = 20, a file's first places
  lifting each other), not this crate's.
- The repository and who asks are `source::Folder`: there is no Repository nor Asker of this crate. Who signs a
  note is the `by` argument, whose default the command line and the tool server set.
- Questions are a clap and serde enum, not Parameters and Arguments of this crate: the libraries refuse an
  unknown argument and read each value. Errors are `anyhow` texts, not one sum of cases.
- Notes come along by copying the whole store from the cache to `arch/` when there is no index in `arch/`; the
  old one stays. The lock is on the directory. `has_moved` asks only where the index of the same root would be
  now, not whether the root itself would be found elsewhere.
- `refresh` says whether it read the code; answers do not carry it.
- `explore` gives what a whole one holds with it even where the whole one had no room; it tells a link by the
  first of found that is or holds the user, not the innermost, each text once in the order of the text, not each
  pair once in the order of places.
- `like` of a file finds nothing like it (a file is no answer of `about`), and says so.
- The `.gitignore` is written beside an index in the cache too; it hides `arch.db*`.
