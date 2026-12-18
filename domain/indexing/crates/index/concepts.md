# index: concepts

The index answers questions about the code of one repository. It keeps what it read, so answers come fast, and it
is never behind the code. This says the code as it is; where it departs from the design made from the
requirements, **Decided** says what it does and why.

Given from below, not designed here; only what is asked of them is named:

- **Git** (`source::Files`): the top of the repository around a directory; the files under it, tracked or not,
  none ignored.
- **Root** (`source::Root`): the root of a repository and the directory who asks is in; a path as written
  there, from the root (`path`, `existing`), and an `Excerpt` of a file's lines, shown numbered, or its text.
- **Cache** (`source::Cache`): whether it holds a blob by its SHA-256; an `Address` loads one, fetched where it is
  not there.
- **Reader** (`source::Code`, `graph`): reads files into code: declarations, uses, texts, mentions. Its version
  is `Builtins::fingerprint`.
- **Store** (`store::Store`): one file; keeps a reading of the code under a fingerprint (`is_of`, `keep`), the
  notes, and finds: `about` (words, and meaning with an `Encoder`), `files`, `declarations` (`get_named`,
  `find_called`, `find_outline`, `find_in_file`, `find_unused`, `count`), `references`, `mentions`, `reach`
  (`find_dependents`, `find_tests`, `find_tests_calling`), `notes`. It gives `Declaration` (a file is one too),
  `Reference`, `Mention`, `Dependent`, `Note`.
- **Changes** (`notify`): what changes on disk under a directory, one by one.
- The linter's version.

## 1. The concepts

Each: what it is · what it alone answers for · holds · can be asked · needs.

### Values

- **Fingerprint**: what the code was as of one reading. · Whether to read it again. · The SHA-256 of: the linter's
  version, the Reader's, whether the model is there, and each file's path, size and time. · `of(root, files,
  model)`, its text. · Nothing.
- **Debounce** (`watcher::Debounce`): when a burst of changes on disk is over. · Quiet 200 ms, at most 1 s from
  the first change. · The two durations (`DISK`). · `settle(changes)`: what else comes until then, or none when
  nothing says what changes any more. · Nothing.
- **Budget** (explore's own): the room left for code in an exploration. · The 24 000 (`ROOM`), counted in
  characters. · Characters left. · `take(text) -> Code` (`Whole`, or `NoRoom` taking nothing). · Code.
- **Part** (`embedding::Part`): one of the model's three files. · Whether that file is the one meant. · Address,
  SHA-256. · `is_kept(cache)`, `fetch(cache)`. · Cache.

### Entities

- **Location**: where the index of a repository is kept, of two kinds (§5). · Which file is the index, and which
  files of the repository are its own. · Its directory. · `of(root, cache)`, `arch(root)`, `cache(root, cache)`,
  `has_arch(directory)` (its `arch/` holds `arch.spec` or an index), `directory`, `file`, `holds(path)`,
  `prepare()` (makes the directory and a `.gitignore` of `arch.db*`, unless there is one). · Cache, Store.
- **Lock**: the right to write the index at one Location. · Only one writes at a time; the others wait. · The
  directory, locked, as `SQLite` has locks of its own on the file. · `take(location)`, given up when dropped. ·
  Location.
- **Definition** (`embedding::Definition`): the model that finds code by meaning, as `models/potion.toml` says. ·
  Whether meaning can be searched. · Name, three Parts. · `own()`, `is_kept(cache)` (all three, nothing fetched). ·
  Part, Cache.
- **Model** (`embedding::Model`): that model, read. · What a text means, as vectors (`store::Encoder`). · Its name,
  the model. · `fetch(definition, cache)` (each part not kept is fetched). · Definition.
- **Index**: the store of one repository's code, kept as the code is. · Being as the code is. · Root, Store,
  Location, Cache, Definition, the Model once read. · Its users: `open(dir, cache)`, `init(dir, cache)`,
  `refresh() -> bool` (whether it read the code), `has_moved()`, `root()`, `store()`; the crate: `about(text, n)`,
  `has_model()`, `status()`. · Root, Git, Location, Lock, Fingerprint, Definition, Model, Reader, Store.
- **Subject**: what a name stands for in an Index: a declaration, of a file or what is in one. · What notes are on
  and questions about one thing ask. · The Index, the Declaration. · `named(index, name)`, `new(index,
  declaration)`, `declaration`, `notes() -> [Note]` (of a file: also on what is in it), `callers() ->
  Users<Caller>`, `callees() -> [Callee]`, `code()` (from its lead line, numbered; none of a file), `like(n)`,
  `detail()`, `impact(depth)`, `note(text, author)`. · Index, the answers.
- **Watcher**: a watch of a repository's files that keeps its Index as the code is. · When to bring the Index up
  to date, and whom to tell. · The Index, the Changes. · `new(index)` (watches from then on), `run(listener)`. ·
  Index, Location, Debounce.
- **Question**: what can be asked, one kind each (§5). · How each is answered. · Its arguments, and what each is
  where it is not given (`question/default.rs`). · `answer(index) -> Answer`. · Index, Subject, Budget, the
  answers.

### Answers

**Answer** is what a question is answered with, of a kind each (§5); every kind gives JSON (`Serialize`) and a
text (`Display`), each kind in its file of `answer/`, with the parts only it holds. Their parts:

- **Declaration** (`answer::Declaration`; the store's is written `store::Declaration` where both are meant):
  something declared, in one line: `bank.py:12  pub function save(amount)`. `From<&store::Declaration>`.
- **Declarations**: Declarations, the first of more where more were found than asked for (`first(found, n)`);
  its text says `nothing` of none and `these are the first n: there are more`; its JSON is a list, or `{places,
  more}`.
- **Users<T: User>**: what uses something, certain first, then what may by a name alone, without what is certain
  (`new`). Two kinds of **User**: **Caller** (`bank.py:8  method pay`: a declaration that uses, and where; from a
  Reference or a Mention) and **Suite** (a file of tests that reaches the files a change is of). What differs is said
  by `User`: the text of none, the heading of the maybes, whether JSON leaves out none of them.
- **Callee**: where what is used is declared, or its package or library; from a Reference, none where that is not
  known.
- **Note**: a store::Note and whether what it is of is there no more by that name (`new(note, declared)`, from
  what is declared in its file now). `notes` lists it: what of, who, what, whether gone. Show and explore give
  each as its `line()`: `ada on save: rounds down`, `ada: …` on a file, in JSON too.
- **Detail** (`show`): Declaration, Notes, code, Users of Callers, Callees.
- **Exploration** (`explore`, `answer::exploration`): **File**s (a path, its **Piece**s: Declaration, Notes,
  counts of users, **Code**: `Whole`, `Parts`, `NoRoom`) and **Reference**s (`pay uses save at bank.py:8`).
- **Impact** (`answer::impact`): **Step**s (depth, Declaration; `From<&Dependent>`), and the maybes.
- **Status**.

### Processes

- **refresh** (Index): read the code again when, and only when, the Fingerprint changed.
- **run** (Watcher): keep an Index as the code is while the disk changes, telling the listener.
- **init** (Index): fetch the Model, then open the Index in `arch/`.
- **answer** (Question): from the Index as last refreshed.

## 2. How the smaller make the larger

```
Index
├── Root (source)
├── Location ─── Cache, Store::FILE
├── Lock ─── Location
├── Fingerprint
├── Definition ─── Part ─── Cache
├── Model ─── Definition
└── Store (store)
Subject ─── Index, Note, Caller, Callee, Users, Detail, Impact, Step, Declaration
Question ─── Index, Subject, Budget, Answer
Answer ─── Declarations, Detail, Exploration, Users<Caller>, Callee, Impact, Users<Suite>, Note, Status
Watcher ─── Index, Debounce
```

## 3. The order

| layer | concepts | needs |
|---|---|---|
| 0 | given: Git, Root, Cache, Reader, Store, Changes, linter's version | — |
| 1 | Fingerprint, Debounce, Part, the answers (`answer/`) | 0 |
| 2 | Definition, Location, Budget | Part, Cache, Store, Code |
| 3 | Model, Lock | Definition, Location |
| 4 | Index | Root, Git, Location, Lock, Fingerprint, Definition, Model, Reader, Store, Status |
| 5 | Subject, Watcher | Index, the answers; Debounce |
| 6 | Question (`question/`) | Index, Subject, Budget, the answers |

No circle. Where two seemed to need each other, this is how it was undone:

- A repository is found by an index in `arch/`, and an index is kept by its repository: both ask
  `Location::has_arch`, which knows only a directory.
- Files of the code leave out the index's own: the Index asks its Location, which knows no Index.
- Whether the index moved: the Index asks `Location::of` anew.
- Watcher tells what refresh found: `refresh` says whether it read the code; the Index knows no Watcher.
- The answers know no Index: what is asked of one thing is in Subject, of several in `question/`.

Modules: `embedding` (Definition, Part, Model), `location`, `lock`, `fingerprint`, `index`, `subject`, `answer`
(a file for each kind, with the parts only it holds: `exploration`, `impact`; and one for each part several
hold), `question` (Question; `question/`: `default`, `explore` with its Budget, `find`, `affected`, `notes`),
`watcher` (`watcher/debounce`). A crate's modules are one directory deep, as `arch/arch.spec`'s tree has them.

## 4. The main flows

```
Index.open(dir, cache):
  root = the nearest directory from dir up to the Git top that Location.has_arch, else that top
  return Index.of(root, Location.of(root, cache), cache, no model yet)

Index.init(dir, cache):
  root as above; model = Model.fetch(Definition.own(), cache)        or no index is made
  return Index.of(root, Location.arch(root), cache, model)

Index.of(root, location, cache, model):
  location.prepare()
  with Lock.take(location):
    if location.file is not there and Location.cache(root).file is: copy that store to location.file
    store = Store.open(location.file)
  index.refresh()

Index.refresh():
  files = Git's files of root, without those location.holds
  now = Fingerprint.of(root, files, has_model())
  if store.is_of(now): return false
  with Lock.take(location):                            -- the others wait here
    if store.is_of(now): return false                  -- another read it while we waited
    store.keep(Reading(now, the code read), the Model where has_model())
  return true

Index.has_moved():  location != Location.of(root, cache)

Subject.named(index, name):
  `::` is `.`; the text before its last `:`, or all, is a path where the asker's root has it
  store.declarations().get_named(path:rest, or the text as it was)     -- the store tells a line from a name

Question.answer(index):
  explore(text, n):  found = index.about(text, n) or "ask in other words"
    each found: whole = under 60 lines, or holding none of found
    left out: what a whole one of found holds; the rest, the most first: Budget.take(code) where whole, else Parts
      (Budget: 24 000 characters)
    by file (where the first given of it comes), each file in declaration order
    references: for each `to` of found, each use of it: the first of found that is or holds the user, and does not
      hold `to`; as `user uses to at place`, each text once, in the order of the text
  about(text, n):  Declarations of index.about, or "ask in other words"
  find(name, n):   store.find_called(name, n + 1): Declarations.first(n); none, and a `.` or `:` in it: Subject.named
  like(name, n):   index.about(its code, all), of its kind (function and method one), not it, not holding or held
  show(name):      Subject.detail()
  outline(file), files(dir = "."), unused(dir = "."): the store's, of the asker's path
  callers, callees, impact(depth = 3): the Subject's
  affected(files): Users of Suites: store.reach().find_tests, find_tests_calling
  note(name, text, by): Subject.note, `noted on` its place
  notes(dir = "."): every note under it, as a Note: whether its whole name is still declared in its file
  status(): index.status()

Watcher.new(index): watch root
Watcher.run(listener):
  if index.refresh() and not listener(): stop
  loop:
    first = the next change                            or stop: nothing says what changes any more
    more = Debounce.DISK.settle(changes)               or stop
    if one of them may be of the code (none in `.git`, none location.holds; one not said is one)
      and index.refresh() and not listener(): stop
```

## 5. Where the cases differ

**Question** — an enum: clap reads it from a command line, serde from a tool's arguments (refusing one it does
not know), schemars says each to an agent. One more: a variant, and its arm in `answer`.

| kind | arguments | answer |
|---|---|---|
| `explore` | question, `max` 12 | Exploration |
| `about` | question, `max` 12 | Declarations |
| `find` | name, `max` 30 | Declarations |
| `like` | name, `max` 12 | Declarations |
| `show` | name | Detail |
| `outline` | file | Declarations |
| `files` | `within` `.` | Paths |
| `callers` | name | Users of Callers |
| `callees` | name | Uses: Callees |
| `impact` | name, `depth` 3 | Impact |
| `affected` | files | Tests: Users of Suites |
| `unused` | `within` `.` | Declarations |
| `note` | name, text, `by` (`me` on a command line, `an agent` from a tool) | Noted: where |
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
- The repository and who asks are `source::Root`: there is no Repository nor Asker of this crate. Who signs a
  note is the `by` argument, whose default the command line and the tool server set.
- Questions are a clap and serde enum, not Parameters and Arguments of this crate: the libraries refuse an
  unknown argument and read each value. Errors are `anyhow` texts, not one sum of cases.
- Notes come along by copying the whole store from the cache to `arch/` when there is no index in `arch/`; the
  old one stays. The lock is on the directory. `has_moved` asks only where the index of the same root would be
  now, not whether the root itself would be found elsewhere.
- `refresh` says whether it read the code; answers do not carry it.
- `explore` gives what a whole one holds with it even where the whole one had no room; it tells a reference by the
  first of found that is or holds the user, not the innermost, each text once in the order of the text, not each
  pair once in the order of places.
- `like` of a file finds nothing like it (a file is no answer of `about`), and says so.
- The `.gitignore` is written beside an index in the cache too; it hides `arch.db*`.
- A crate's modules are one directory deep, as `arch/arch.spec`'s tree has them: the parts of an exploration and
  the step of an impact are in `answer/exploration.rs` and `answer/impact.rs` (`answer::exploration::Piece`,
  `answer::impact::Step`), and explore's Budget in `question/explore.rs`, not in a directory of their own.
- A note is one `answer::Note` whatever answer gives it: show and explore also say of each whether what it is of
  is there no more, from what is declared in its file (one more read of the store for each thing shown), though
  only `notes` prints it. Show and explore give each note as its line, in JSON too, as before.
- The JSON keeps its words where the code has new ones: `sure` (certain), `used_by` (users), `links` (references),
  `meaning` (whether there is the model), `is` (a header), `noted` (where a note went), `places` (a cut list).
