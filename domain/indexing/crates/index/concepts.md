# index: concepts

The index answers questions about the code of one repository. It keeps what it read, so answers come fast, and it
is never behind the code. This says the code as it is; where it departs from the design made from the
requirements, **Decided** says what it does and why.

Given from below, not designed here; only what is asked of them is named:

- **Git** (`source::Files`): the top of the repository around a directory; the files under it, tracked or not,
  none ignored.
- **Root** (`source::Root`): the root of a repository and the directory who asks is in; a path as written
  there, from the root (`path`, `existing`), and an `Excerpt` of a file's lines, shown numbered, or its text.
- **Cache** (`download::Cache`): whether it holds a blob by its SHA-256; an `Address` loads one, fetched where it is
  not there.
- **Reader** (`source::Builtins`) retains one engine and the last active grammars per open index.
  A rebuild reads current package modules and recomputes the entire graph. `Languages::fingerprint`
  covers embedded definitions. `Builtins::reader_fingerprint` hashes the bytes of active unpinned local
  package readers. A replacement triggers a rebuild on the next refresh, even without a project edit.
  The toolbox keeps the latest successfully opened directory. Switching releases the previous index
  when its last query finishes.
- **Store** (`store::Store`): one file; keeps a Snapshot of the code under its `Fingerprint` (`is_of`, `keep`), the
  notes, and finds: `about` (words, and meaning with an `Encoder`), `files`, `declarations` (`get_named`,
  `find_by_name`, `find_outline`, `find_in_file`, `find_unused`, `count`), `references`, `mentions`,
  `dependents` (`find_of`, `find_tests`, `find_tests_mentioning`), `notes`. It gives `Declaration` (a file is one too),
  `Reference`, `Mention`, `Dependent`, `Note`.
- **Changes** (`notify`): the native callback queues the first relevant timestamp in a single slot.
  A pending refresh covers the whole repository. Events arriving during indexing can wake the next refresh.
- The linter's version.

## 1. The concepts

Each: what it is · what it alone answers for · holds · can be asked · needs.

### Values

- **Fingerprint** (`store::Fingerprint`) lets the index skip unchanged repositories. `fingerprint::of` hashes
  the linter and reader versions, model availability and each path, size and modification time. Unix also
  includes device, inode and change time. Other platforms include creation time when available. Identical
  metadata can hide a content change. The words-only fingerprint changed to force one cleanup of
  unused vectors in older offline indexes.
- **QUIET**, **LIMIT**: wait for 200 ms of quiet or 1 s from the first notification, whichever comes first.
  `settle` drains signals without keeping the paths.
- **Budget** (explore's own): the room left for code in an exploration. · The 24 000 (`ROOM`), counted in
  characters. · Characters left. · `take(text) -> Code` (`Whole`, or `NoRoom` taking nothing). · Code.
- **Download** (`embedding::Download`): one of the model's three files. · Whether that file is the one meant. ·
  Address, `hash::Sha256`, read when it is made. · `new(url, sha256)`, `is_kept(cache)`, `cached(cache)`, `fetch(cache)`. · Cache.

### Entities

- **Storage**: where the index of a repository is kept, of two kinds (§5). · Which file is the index, and which
  files of the repository are its own. · Its directory. · `of(root, cache)`, `arch(root)`, `cache(root, cache)`,
  `has_arch(directory)` (its `arch/` holds `arch.spec` or an index), `directory`, `file`, `holds(path)`,
  `prepare()` (creates the directory and a local `.gitignore` if absent). Generated rules cover the database,
  sidecars, workflow lock and proposal files. Source names such as `arch.db_helpers.py` stay visible. For Git-visible files, `holds` asks `store::local::is_internal` about the exact path.
- **Lock**: the right to write the index where it is kept. · Only one writes at a time; the others wait. · The
  directory, locked, as `SQLite` has locks of its own on the file. · `take(storage)`, given up when dropped. ·
  Storage.
- **Definition** (`embedding::Definition`): the model that finds code by meaning. · Whether meaning can be
  searched. · Name, three Downloads. · `potion()`, the one offered (potion-code-16M, its digests read as it is made), `is_kept(cache)`
  (all three, nothing fetched). · Download, Cache.
- **Model** (`embedding::Model`): that model, read. · What a text means, as vectors (`store::Encoder`). · Its name,
  the model. · Only `init` calls `fetch`. Ordinary reads use `cached`, which verifies each part locally
  on load. An observed missing part disables semantic queries and a later load rechecks the files.
- **Index**: the store of one repository's code, kept as the code is. · Being as the code is. · Root, Store,
  Storage, Cache, the Model once read. · Its users: `open(dir, cache)`, `init(dir, cache)`,
  `refresh() -> bool` (whether it read the code), `open_or_refresh(dir, cache, recent)`, `root()`, `store()`; the crate: `about(text, n)`,
  `has_model()`, `status()`. · Root, Git, Storage, Lock, Fingerprint, Definition, Model, Reader, Store.
- **Subject** (`question::subject`): what a name stands for in an Index: a declaration, of a file or what is in
  one. · What notes are on and questions about one thing ask. · The Index, the Declaration. · `named(index,
  name)`, `new(index, declaration)`, `declaration`, `notes()` (each as its line: `ada on save: rounds down`, `ada:
  …` on a file; of a file, also those on what is in it), `callers() -> Users<Caller>`, `callees() -> [Callee]`,
  `code()` (from its lead line, numbered; none of a file), `like(n)`, `detail()`, `impact(depth)`, `note(text,
  author)`. · Index, the answers.
- **Watcher**: a watch of a repository's files that keeps its Index as the code is. · When to bring the Index up
  to date, and whom to tell. · The Index, the Changes. · `new(directory, cache)` (registers before indexing), `run(listener)`. ·
  Index, Storage, `settle`.
- **Question**: what can be asked, one kind each (§5). · How each is answered. · Its arguments, and what each is
  where it is not given (`question/defaults.rs`). · `answer(index) -> Answer`. · Index, Subject, Budget, the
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
- **Callee**: where what is used is declared, or its package or library; `From<&store::Reference>`, of which the
  store gives none that is not known for certain.
- **Note**: a store::Note and whether what it is of is there no more by that name (`new(note, declared)`, from
  what is declared in its file now): what `notes` lists: what of, who, what, whether gone.
- The notes on one thing, as show and explore give them: the lines `Subject::notes` makes, in JSON too, written
  under it by `note::show` (`note: ada on save: rounds down`).
- **Detail** (`show`): Declaration, the lines of its notes, code, Users of Callers, Callees.
- **Exploration** (`explore`, `answer::exploration`): **File**s (a path, its **Piece**s: Declaration, the lines of
  its notes, counts of users, **Code**: `Whole`, `Members`, `NoRoom`) and **Reference**s (`pay uses save at
  bank.py:8`). `new(pieces, references)` puts each piece, paired with the store's Declaration it is of, in its
  file: the files in the order of their first piece, each file's pieces as declared.
- **Impact** (`answer::impact`): **Dependent**s (depth, Declaration; `From<&store::dependents::Dependent>`), and the
  maybes.
- **Status**.

### Processes

- **refresh** (Index): read the code again when, and only when, the Fingerprint changed.
- **run** (Watcher): keep an Index as the code is while the disk changes, telling the listener; its failure
  is the run's.
- **init** (Index): fetch the Model, then open the Index in `arch/`.
- **answer** (Question): from the Index as last refreshed.

## 2. How the smaller make the larger

```
Index
├── Root (source)
├── Storage ─── Cache, Store::FILE
├── Lock ─── Storage
├── Fingerprint (store)
├── Definition ─── Download ─── Cache
├── Model ─── Definition
└── Store (store)
Subject ─── Index, Note, Caller, Callee, Users, Detail, Impact, Dependent, Declaration
Question ─── Index, Subject, Budget, Answer
Answer ─── Declarations, Detail, Exploration, Users<Caller>, Callee, Impact, Users<Suite>, Note, Status
Watcher ─── Index, settle (QUIET, LIMIT)
```

## 3. The order

| layer | concepts | needs |
|---|---|---|
| 0 | given: Git, Root, Cache, Reader, Store, Changes, linter's version | — |
| 1 | Fingerprint, QUIET and LIMIT, Download, the answers (`answer/`) | 0 |
| 2 | Definition, Storage, Budget | Download, Cache, Store, Code |
| 3 | Model, Lock | Definition, Storage |
| 4 | Index | Root, Git, Storage, Lock, Fingerprint, Definition, Model, Reader, Store, Status |
| 5 | Subject (`question/subject.rs`), Watcher | Index, the answers; QUIET and LIMIT |
| 6 | Question (`question/`) | Index, Subject, Budget, the answers |

No circle. Where two seemed to need each other, this is how it was undone:

- A repository is found by an index in `arch/`, and an index is kept by its repository: both ask
  `Storage::has_arch`, which knows only a directory.
- Files of the code leave out the index's own: the Index asks its Storage, which knows no Index.
- Whether the index moved: the Index asks `Storage::of` anew.
- Watcher tells what refresh found: `refresh` says whether it read the code; the Index knows no Watcher.
- The answers know no Index: what is asked of one thing is in Subject, of several in `question/`.

Modules: `embedding` (Definition, Download, Model), `storage`, `lock`, `fingerprint`, `index`, `answer`
(a file for each kind, with the parts only it holds: `exploration`, `impact`; and one for each part several
hold), `question` (Question; `question/`: `defaults`, `subject`, `explore` with its Budget, `find`, `affected`,
`notes`), `watcher`. A crate's modules are one directory deep, as `arch/arch.spec`'s tree has them.

## 4. The main flows

```
Index.open(dir, cache):
  root = the nearest directory from dir up to the Git top that Storage.has_arch, else that top
  return Index.of(root, Storage.of(root, cache), cache, no model yet)

Index.init(dir, cache):
  root as above; model = Model.fetch(Definition::potion(), cache)       or no index is made
  return Index.of(root, Storage.arch(root), cache, model)

Index.of(root, storage, cache, model):
  storage.prepare()
  with Lock.take(storage):
    if storage.file is not there and Storage.cache(root).file is: copy that store to storage.file
    store = Store.open(storage.file)
  index.refresh()

Index.refresh():
  if store.is_of(capture().fingerprint): return false
  with Lock.take(storage):
    inputs = capture()                     -- Git files excluding storage, fingerprint and reader identities
    twice at most:
      if store.is_of(inputs.fingerprint): return false
      snapshot = read(inputs)
      current = capture()
      if current.fingerprint == inputs.fingerprint:
        store.keep(snapshot, model(inputs.model))
        return true
      inputs = current
    fail aborted

Index.open_or_refresh(dir, cache, recent):
  root = Root.repository(dir, Storage.has_arch)
  storage = Storage.of(root.directory, cache)
  if recent has the same canonical caller directory, root directory, cache path, storage path and database file identity:
    return recent, recent.refresh()
  release the previous connection
  return Index.of(root, storage, cache, no model yet)

Subject.named(index, name):
  `::` is `.`; the text before its last `:`, or all, is a path where the asker's root has it
  store.declarations().get_named(path:rest, or the text as it was)     -- the store tells a line from a name

Question.answer(index):
  explore(text, n):  found = index.about(text, n) or "ask in other words"
    whole = those of found under 60 lines, or holding none of found
    in one pass over found, the most first, leaving out what one of whole holds:
      its piece, with Budget.take(its code) where it is whole, else Members         (Budget: 24 000 characters)
    Exploration.new: by file (where the first piece of it comes), each file in declaration order
    references: for each `to` of found, each use of it: the first of found that is or holds the user, and does not
      hold `to`; as `user uses to at place`, each text once, in the order of the text
  about(text, n):  Declarations of index.about, or "ask in other words"
  find(name, n):   store.find_by_name(name, n + 1): Declarations.first(n); none, and a `.` or `:` in it: Subject.named
  like(name, n):   index.about(its code, all), of its kind (function and method one), not it, not holding or held
  show(name):      Subject.detail()
  outline(file), files(dir = "."), unused(dir = "."): the store's, of the asker's path
  callers, callees, impact(depth = 3): the Subject's
  affected(files): Users of Suites: store.dependents().find_tests, find_tests_mentioning
  note(name, text, by): Subject.note, `noted on` its place
  notes(dir = "."): every note under it, as a Note: whether its whole name is still declared in its file
  status(): index.status()

Watcher.new(directory, cache): register recursive notifications before indexing or poll every 2 seconds
  native callback:
    wake on rescan, missing paths, watcher errors, database replacement or source changes
    keep one pending wakeup, never block
Watcher.run(listener):
  loop:
    wait for the next settled burst or timer tick
    reopen or refresh the index
    if aborted: wait for quiet or deadline, then retry without waiting for another event
    propagate other errors
    if published and not listener(): stop
    stop if disconnected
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

**Storage** — `Arch` (`arch/` of the root) and `Cache` (`indexes/` of the cache, by the SHA-256 of the root's
path). Both `prepare` alike. Of `Cache`, no file of the repository is its own.

**Code** of a piece — `Whole(text)`, `Members` (told by its members that were found), `NoRoom`.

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
  old one stays. The lock is on the directory. Before reusing an index, `open_or_refresh` resolves the
  caller’s directory and checks which database occupies the path. On Unix the device and inode identify
  the file. Other platforms use creation time. A stale handle rejects refresh before publishing.
- `refresh` says whether it read the code; answers do not carry it.
- The Fingerprint is the store's type: the index makes one with `fingerprint::of` and has none of its own, so one
  thing has one word and one type in both crates.
- Subject is in `question/`, beside the questions, as only they ask of it.
- `explore` gives what a whole one holds with it even where the whole one had no room; it tells a reference by the
  first of found that is or holds the user, not the innermost, each text once in the order of the text, not each
  pair once in the order of places.
- `like` of a file finds nothing like it (a file is no answer of `about`), and says so.
- The same ignore rules apply beside a cached index.
- A crate's modules are one directory deep, as `arch/arch.spec`'s tree has them: the parts of an exploration and
  what an impact goes to are in `answer/exploration.rs` and `answer/impact.rs` (`answer::exploration::Piece`,
  `answer::impact::Dependent`), and explore's Budget in `question/explore.rs`, not in a directory of their own.
- Show and explore give each note as its line, in JSON too, as before; only `notes` says whether what a note is
  of is there no more, which takes a read of what is declared in its file.
- The model offered is one, written in the code: `Definition::potion()`, whose digests are read as it is made, and
  read by a test, so that a misspelt one is found there and not when the model is downloaded. It keeps the name
  `Definition`, which a reviewer would have made `Manifest`: that word is a rule's manifest in `sdk`, as
  `Definition` is a language's in `lang`, and `embedding::Definition` says of what it is.
- The answers that hold users and uses keep their names, `Users`, `Uses` and `Tests`, which a reviewer would have
  made `Callers`, `Callees` and `Suites`: then `Answer` would share five of `Question`'s members, which
  `arch/arch.spec`'s `twins` refuses.
- The JSON keeps its words where the code has new ones: `sure` (certain), `used_by` (users), `links` (references),
  `meaning` (whether there is the model), `is` (a header), `noted` (where a note went), `places` (a cut list).
