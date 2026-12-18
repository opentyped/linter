# index: concepts

The index answers questions about the code of one repository. It keeps what it read, so answers come fast, and it
is never behind the code. This is the design from what is asked; what is decided where the asking is not plain
is marked **Decided**.

Given from below, not designed here; only what is asked of them is named:

- **Git**: the top of the repository around a directory; the files under it, tracked or not, none ignored, each with
  its size and the time it was last written.
- **Cache**: whether it holds a blob by its SHA-256, and where; fetch an address against a SHA-256; a room for
  indexes.
- **Reader**: reads files into code: per file its language and whether it is a test (a file of tests, or one with a
  test in it); what is declared, what uses what, the texts, the names written. It has a version: how its languages
  are read.
- **Store**: opens a file (a missing or empty one as empty, with no fingerprint); names the files it keeps beside
  its file; keeps the code, a fingerprint, the notes; finds by words, and by meaning with a model's files under its
  name; judges what is unused. It gives `Symbol` (whole name, kind, header, place, span, holder) and `Use` (user,
  place, target); the user of a use is the innermost Symbol around its place, or none at the top of a file.
- **Changes**: what changes on disk under a directory, one by one, until nothing says so any more.
- **Listener**: who is told that the code was read again, and answers `Go` or `Stop`.
- The linter's version.

## 1. The concepts

Each: what it is · what it alone answers for · holds · can be asked · needs.

### Values

- **Path**: a file or directory of the repository, relative to its root, `/` between parts. · How a file is written
  in an answer. · Parts. · `under(dir)`, `parent`, `first_part`. · Nothing.
- **Place**: a line of a file. · The `bank.py:8` of every answer. · Path, line. · Its written form, its order (path,
  then line). · Path.
- **Digest**: a SHA-256. · Whether bytes are the ones meant. · 32 bytes. · Equality, hex. · Nothing.
- **Author**: who wrote a note: `me`, `an agent`, or an architect's name. · How a note is signed. · A text. ·
  Its text. · Nothing.
- **Name**: what was written to ask for something, before it is looked up. · Which form a written name has. ·
  One of: a path text; a holder path (segments); a path text and a holder path; a path text and a line. ·
  `parse(text)`, `has_holder_mark` (a `.` or `:` in it). · Nothing.
  **Decided**: the first single `:` (one with no `:` beside it) ends a path text: after it, digits are a line, else
  a holder path. Without one, text that has a `/`, or is `.` or `..`, is a path text; other text is bare. Segments
  are split at `.` and `::`. A bare text that names a file is that file, else a holder path: a symbol can always be
  asked for by its line, a file only by its path.
- **Change**: one change on disk. · Whether it can wake the index. · A Path, or none when it cannot be said. ·
  `counts(location)`: none counts; a path counts unless its first part is `.git` or the Location holds it. · Path.
- **Debounce**: when a burst of changes on disk is over. · Quiet 200 ms, at most 1 s from the first change. · The two
  durations. · `due(first, last) -> Instant`: the earlier of `last + 200 ms` and `first + 1 s`. · Nothing.
- **Snippet**: the lines of one declaration's code. · How code is shown. · First line, lines. · Size in characters,
  text with or without line numbers. · Nothing.
- **Budget**: the room left for code in one answer. · The 24 000 characters of `explore`. · Characters left. ·
  `take(snippet) -> Fits | NoRoom` (`NoRoom` takes nothing). · Snippet.
- **Target**: what a use goes to, of four kinds (§5). · What a use means. · See §5. · Its kind. · Symbol.
- **Split**: the uses of something, certain first, then maybes. · That a maybe is never at a certain place. ·
  Certain uses, maybe uses. · `certain`, `maybe`, `is_empty`. · Use.
- **Ranking**: symbols in order of how much they are about a text. · The order of `explore` and `about`. ·
  Symbols with ranks. · `fuse(words, meaning)`, `first(n)`, `files()` (by their best rank), `in(path)` (by line). ·
  Symbol. **Decided**: reciprocal rank fusion, k = 60; without the model, words alone.
- **Parameter**: what a question takes. · How an argument is read. · Name, what it is for, kind (`text`, `name`,
  `count`, `directory`, `paths`), a default or none. · `read(texts) -> value | BadValue(name, text)`. · Nothing.
- **Arguments**: what who asks gave a question: names to texts, one or more each. · Nothing of its own beyond the
  giving. · The map. · `get(name)`, `names`. · Nothing.
- **Part**: one of the model's three files: its vectors, how a text is cut into pieces, how the two are used. ·
  Whether that file is the one meant. · Address, Digest. · `present(cache) -> file | Absent`,
  `fetch(cache) -> file | Failed(part, why)`. · Digest, Cache.

### Entities

- **ArchDir**: the `arch/` directory of a directory. · Whether it claims a repository: it holds `arch.spec` or an
  index. · Its directory. · `claims()`, `index_file`, `prepare()` (makes it; writes `.gitignore`, listing the index
  file and the files the Store keeps beside it, unless there is one). · Store.
- **Model**: the model that finds code by meaning. · Whether meaning can be searched. · Name, three Parts. ·
  `present(cache) -> Present(files) | Absent` (all three in the cache, nothing fetched), `fetch(cache) -> Fetched |
  Failed(part, why)` (each part not present). · Part, Cache.
- **Repository**: the directory the questions are about. · Where the root is. · Root, Git top, the directory it was
  found from. · `around(dir) -> Repository | NotInGit`, `root`, `from`. · Git, ArchDir.
  The nearest directory from `dir` up to the Git top whose ArchDir claims it; else the top.
- **Asker**: who asks, standing in a directory. · Where its paths start, how its notes are signed. · Its directory
  (absolute), its Author: the command line gives `me`, the tool server `an agent`, an architect its name. ·
  `path(text, repository) -> Path | Outside(text)`, `here(repository) -> Path`, `author`. · Repository, Path, Author.
- **Location**: where the index of a repository is kept, of two kinds (§5). · Which file is the index. · The
  index file. · `of(repository, cache)` (Arch when the root's ArchDir claims it, else Cache), `in_arch(repository)`,
  `in_cache(repository, cache)`, `file`, `exists()`, `holds(path)` (the path is the index file or a file the Store
  keeps beside it), `prepare()`, `remove()`. · Repository, ArchDir, Cache, Store.
- **Lock**: the right to write the index of one Location. · Only one writes at a time; the others wait. · An
  exclusive lock on the index file itself, so nothing more is written beside it. · `take(location)`, released when
  dropped. · Location.
- **Index**: the store of one repository's code, kept as the code is. · Being as the code is. · Repository,
  Location, Store, the Model, the Model's presence as of the last refresh. · `open(dir, cache, model)`,
  `open_at(repository, location, cache, model)`, `init(dir, cache, model)`, `refresh() -> Read | Current`,
  `still_where_opened()`, `root`, `store`, `meaning() -> Present(files) | Absent`, and its views, for this crate
  alone: `files`, `sources`, `symbols`, `uses`, `notes`. · Repository, Location, Lock, Fingerprint, Model, Reader,
  Store, the views.
- **Watcher**: a watch of a repository's disk that keeps one Index as the code is. · When to bring the Index up to
  date, and whom to tell. · Index, Changes, Listener, Debounce. · `run()`. · Index, Change, Debounce.

### Collections

- **Files** of **File** (Path, size, time): the files of the code, as Git lists them, without the index's own. ·
  What `files` lists and the Fingerprint sees. · `list(git, repository, location)`, `get(path)`, `find_under(dir)`
  (by path), `count`. · Git, Repository, Location, Path.
- **Sources** of **Source** (Path, language, test): the files of the code as the Reader judged them. · Which files
  are tests. · `get(path)`, `find_tests`, `count`, `count_tests`, `count_by_language`. · Store, Path.
- **Symbols** of Symbol: what is declared in the code. · Which declaration a name or a text points to. ·
  `get(path, whole name)`, `find_by_name(pattern)` (simple names, case folded; with `*`, `*` is any text and the
  whole simple name must match; without, a part will do), `find_matching(segments, path or none)` (whole names that
  end in the segments, segment by segment), `find_in(path)` (by line), `holds(outer, inner)`, `count`,
  `find_about(text, n) -> Ranking` (words, and meaning when the Model is present), `find_like(symbol, n)` (by
  meaning, of its kind, function and method one kind, not itself, nor what holds it or is in it),
  `find_unused(dir)` (as the Store judges), `snippet(symbol)`. · Store, Model, Ranking, Snippet, Path.
- **Notes** of **Note** (Subject, Author, text, when): what was noted on the code. · What is noted on what. ·
  `add(subject, author, text) -> Note | Blank`, `add_all(notes)` (a note equal to one there is not added again),
  `find_on(subject)` (of a file: all on it and on what is in it), `all` (in the order noted). · Store, Subject,
  Author.
- **Questions**: every kind of Question. · Which questions there are. · The list. · `all`,
  `get_by_name(name) -> Question | UnknownQuestion(name)`. · The kinds.

### Maps and relations

- **Subject**: what a name stands for: a file, or a symbol by its path and whole name. · What notes are on and
  questions are about. · See §5. · `named(name, asker, repository, files, symbols) -> Subject | Unknown(name) |
  Ambiguous(places)`, `symbols(symbols)` (a symbol: itself; a file: what it declares), `exists(files, symbols)`,
  `written` (`two.py:One.run`), `place(symbols)`. · Name, Asker, Files, Symbols, Place.
  **Decided**: a path and a line is the declaration that begins there, the outermost of several; else the innermost
  holding the line.
- **Fingerprint**: what the code was as of one reading. · Whether to read it again. · Files (each path, size,
  time); the linter's version; the Reader's version; the Model's name, or none when absent. · Equality, `files`,
  `model`. · Files, Reader, Model.
- **Uses**: what uses what. · Who uses something, and what it uses. · The Store's uses. ·
  `find_of(subject) -> Split` (certain: targets `Declared` of it; maybes: targets `Unknown` written with its simple
  name, at places not already certain), `find_by(subject)` (targets not `Unknown`, each once, in the order of first
  use), `count_of(symbol) -> (certain, maybe)`, `among(ranking)` (certain uses whose target is in the ranking and
  whose user is, or is inside, another of it, given as the innermost such). · Store, Symbols, Subject, Target,
  Split. Of a file: the uses of what it declares, without those inside it.

### Processes

- **refresh** (Index): read the code again when, and only when, the Fingerprint changed.
- **run** (Watcher): keep an Index as the code is while the disk changes, telling the Listener.
- **init** (Index): fetch the Model, then make the Index in `arch/`.
- **ask**: from Arguments, a Question, refreshed, answered.

## 2. How the smaller make the larger

```
Index
├── Repository ─── Git, ArchDir ─── Store
├── Location ─── Repository, ArchDir, Cache, Store
├── Lock ─── Location
├── Fingerprint
│   ├── Files ─── File ─── Path
│   ├── Reader's version, linter's version
│   └── Model ─── Part ─── Digest, Cache
└── Store
    ├── Sources ─── Source
    ├── Symbols ─── Symbol, Ranking, Snippet
    ├── Uses ─── Use, Target, Split, Subject ─── Name, Asker, Files, Symbols
    └── Notes ─── Note ─── Subject, Author
Questions ─── Question kinds ─── Parameter, Arguments, Answer, Place, Budget, Asker, Index
Watcher ─── Index, Changes, Change, Debounce, Listener
```

## 3. The order

| layer | concepts | needs |
|---|---|---|
| 0 | given: Git, Cache, Reader, Store (with Symbol, Use), Changes, Listener, linter's version | — |
| 1 | Path, Digest, Author, Name, Debounce, Snippet, Target, Split, Ranking, Parameter, Arguments | 0 |
| 2 | Place, Budget, Part, ArchDir | Path, Snippet, Digest, Cache, Store |
| 3 | Model, Repository | Part, Cache, Git, ArchDir |
| 4 | Asker, Location, Change | Repository, Path, Author, ArchDir, Cache, Store |
| 5 | Lock, Files, Sources, Symbols | Location, Git, Repository, Store, Model, Ranking, Snippet |
| 6 | Subject, Fingerprint | Name, Asker, Files, Symbols, Place, Reader, Model |
| 7 | Uses, Notes | Store, Symbols, Subject, Target, Split, Author |
| 8 | Index, Answer | Repository, Location, Lock, Fingerprint, Model, Reader, Store, the views; Place, Split |
| 9 | the Question kinds, Watcher | Index, Asker, Subject, Parameter, Arguments, Budget, Answer; Change, Debounce |
| 10 | Questions | the Question kinds |

No circle. Where two seemed to need each other, this is how it was undone:

- A repository is found by an index in `arch/`, and an index is kept by its repository: both ask ArchDir, which
  knows only a directory.
- An asker's paths are of the repository, and the repository is found from the asker: Asker holds an absolute
  directory and is given the Repository when it reads a path.
- Files leave out the index's own files: they ask the Location, not the Index.
- Index asks whether it moved: it asks `Repository.around` and `Location.of` anew; Location knows no Index.
- `find` orders by how much is used: the question asks Uses for counts; Symbols know no Uses.
- A note says whether its subject is gone: the Subject asks Files and Symbols; Notes and Symbols know nothing of
  each other.
- A note and a symbol meet in `show`: the question puts them side by side.
- Watcher tells what refresh found: refresh returns `Read | Current`; the Index knows no Watcher.

Modules: `repository` (ArchDir, Repository, Location, Asker), `model` (Model, Part), `files` (File, Files), `code`
(Sources, Symbols, Uses, Target, Split, Subject, Notes, Ranking, Snippet), `index` (Index, Lock, Fingerprint),
`question` (Parameter, Arguments, Answer, Budget, Questions, a file for each kind), `watch` (Watcher, Change,
Debounce). The values of layer 1 live with the first who needs them.

## 4. The main flows

```
Index.open(dir, cache, model):
  repository = Repository.around(dir)                 or NotInGit
  return Index.open_at(repository, Location.of(repository, cache), cache, model)

Index.open_at(repository, location, cache, model):
  location.prepare()                                  -- Arch: ArchDir.prepare(); Cache: makes the room
  store = Store.open(location.file)                   or Unreadable(location.file)
  index = Index(repository, location, store, model)
  old = Location.in_cache(repository, cache)
  if location is Arch and old.exists():
    with Lock.take(location):
      if old.exists():
        index.notes.add_all(Notes(Store.open(old.file) or Unreadable(old.file)).all)
        old.remove()
  return index

Index.refresh():
  meaning = model.present(cache)
  now = Fingerprint(Files.list(git, repository, location), linter version, reader.version, meaning)
  if store.fingerprint == now: return Current
  with Lock.take(location):                           -- the others wait here
    if store.fingerprint == now: return Current       -- another read it while we waited
    if store is empty: store.create()                 -- an empty file is a new index
    code = reader.read(repository.root, now.files)
    store.replace(code, now)
    if meaning is Present(files): store.keep_meaning(code, files, model.name)
  return Read
  -- after either: index.meaning() = meaning; index.files = store.fingerprint.files

Index.still_where_opened():
  Repository.around(repository.from) is that repository, and Location.of(it, cache) is location

Index.init(dir, cache, model):
  repository = Repository.around(dir)                 or NotInGit
  model.fetch(cache)                                  or Failed(part, why): no index is made
  index = Index.open_at(repository, Location.in_arch(repository), cache, model); index.refresh()

ask(question name, arguments, asker, cache, model):
  question = Questions.get_by_name(name)              or UnknownQuestion(name)
  request  = question.parse(arguments)                or UnknownArgument(name) | MissingArgument(name) | BadValue
  index    = Index.open(asker's directory, cache, model); read = index.refresh()
  return question.answer(request, index, asker), read -- Answer: JSON (with `read`) and text

Subject.named(name, asker, repository, files, symbols):
  path text       -> files.get(asker.path(p, repository))                       else Unknown(name)
  bare            -> files.get(asker.path(text, repository)), else symbols.find_matching(segments, none)
  path + holder   -> files.get(asker.path(p, repository)) else Unknown; symbols.find_matching(segments, path)
  path + line     -> symbols.find_in(path): begins there, outermost; else innermost holding the line
  none -> Unknown(name); one -> it; several -> Ambiguous(each as path:line)

explore(text, n):
  ranking = symbols.find_about(text, n)               none: "nothing: ask in other words"
  budget = Budget(24 000); given_whole = {}
  for path in ranking.files(), for s in ranking.in(path):
    if symbols.holds(w, s) for some w in given_whole: skip
    say s.place  s.header, notes.find_on(s), uses.count_of(s)
    if s has under 60 lines, or symbols.holds(s, r) for no other r of ranking:
      if budget.take(symbols.snippet(s)) is Fits: say it; given_whole += s
      else: say "there is no room for its code: `show` it"
  say "## how it hangs together"
  for (r, r', place) in uses.among(ranking), first place of each pair, by place: say "r uses r' at place"

about(text, n):
  symbols.find_about(text, n).first(n), each as its place line   none: "nothing: ask in other words"

find(pattern, n):
  found = symbols.find_by_name(pattern)
  none and Name.parse(pattern).has_holder_mark: answer as show's place of Subject.named(pattern)
  order: simple name equal to pattern, case aside, first; then uses.count_of(s).certain, more first; then by place
  the first n; if more: "and N more"

like(subject, n):
  index.meaning() is Absent -> NoModel; subject is a File -> NotADeclaration(name)
  symbols.find_like(s, n)                             none: NothingLike(name)

show(subject):
  subject.place(symbols)  header, notes.find_on(subject)
  a Symbol: symbols.snippet(s) with line numbers
  uses.find_of(subject) as callers say it; uses.find_by(subject) as callees say it

outline(path):
  files.get(asker.path(path)) or NotThere(path); symbols.find_in(path) by line, each its place line
  none: DeclaresNothing(path)

files(dir = "."):
  files.find_under(asker.path(dir) or Outside(dir)) by path

callers(subject):
  split = uses.find_of(subject); each use, also two by one user: "place  kind name" of its user,
  or "place  path" at the top of a file; certain, then "maybe, by the name alone:" and the maybes

callees(subject):
  uses.find_by(subject): Declared(s) -> place line of s; Package(name) -> its name; Library(language) -> it

impact(subject, depth = 3):
  seen = frontier = subject.symbols(symbols); steps = []
  for i in 1..depth while frontier:
    frontier = users, not in seen, of uses.find_of(f).certain for f in frontier   -- a use at the top of a
    seen += frontier; steps[i] = frontier                                         -- file has no user to follow
  none: "nothing is known to use it"; else "a change goes to N: a at step 1, b at step 2", then each by step, by place
  then "maybe, by the name alone:" and uses.find_of(subject).maybe

affected(paths):
  each: files.get(asker.path(p)) or NotThere(p)
  certain = reach(paths, certain); maybe = reach(paths, certain and maybe) - certain
  reach(paths, kinds):
    reached = paths; seen = frontier = what files declare in paths
    while frontier: for s in frontier, u in uses.find_of(s) of those kinds:
      reached += u.place.path; next += u.user when it is a Symbol not in seen
    seen += next; frontier = next                     -- each symbol once: it ends
    return those of sources.find_tests in reached
  certain tests, by path; then "maybe, by the name alone:" and the maybe tests

unused(dir = "."):
  symbols.find_unused(asker.path(dir) or Outside(dir)) without those whose source is a test, by place

note(subject, text):
  notes.add(subject, asker.author, text)              or Blank; says "noted on " subject.written

notes():
  each of notes.all: subject.written, author, text, and "(it is there no more)" unless subject.exists(files, symbols)

status():
  location.file, files.count, sources.count_tests, sources.count_by_language, symbols.count,
  index.meaning(): Present -> "searches by meaning"; Absent -> "does not search by meaning: `init` gets the model"

Watcher.run():
  if index.refresh() is Read and listener.told(Read) is Stop: stop
  loop:
    first = the next change that counts(location)     or stop: nothing says what changes any more
    last = first; while a change that counts comes before debounce.due(first, last): last = it
    if not index.still_where_opened(): index = Index.open(repository.from, cache, model)
    if index.refresh() is Read and listener.told(Read) is Stop: stop
```

## 5. Where the cases differ

**Question** — the main kind. All share: a name, what it is for, its Parameters, `parse(arguments)` that refuses
an argument it does not know by its name, a missing one without a default, and a value its Parameter cannot read,
and `answer(request, index, asker) -> Answer`. Every **Answer** is structured, gives JSON and a text, says
`nothing` when empty, writes a place as `path:line  header`, and gives uses certain first, then `maybe, by the
name alone:`. Each kind differs in its parameters, its answer, and which of Symbols, Uses, Notes, Sources it asks:

| kind | parameters |
|---|---|
| `explore`, `about` | text, count 12 |
| `find` | text, count 30 |
| `like` | name, count 12 |
| `show`, `callers`, `callees` | name |
| `impact` | name, count `depth` 3 |
| `outline` | text (a file's path) |
| `files`, `unused` | directory `.` |
| `affected` | paths |
| `note` | name, text |
| `notes`, `status` | none |

The command line and the tool server build themselves from `Questions.all`. One more: a file in `question/`, and
one line in `Questions`. No other changes.

**Location** — `Arch` (the index file of the root's ArchDir; `prepare` is the ArchDir's) and `Cache` (in the
cache's room, by the SHA-256 of the root's absolute path; `prepare` makes the room and writes nothing beside it).
Both give `file`, `holds`, `exists`, `remove`.

**Target** — `Declared(symbol)`, `Package(name)`, `Library(language)`, `Unknown(written name)`. Callees take the
first three; maybes come from the last.

**Subject** — `File(path)` or `Symbol(path, whole name)`. Its place: of a file, its path; of a symbol, its
Symbol's place. A note on a file is written `who: text`, on a symbol `who on whole name: text`.

**Errors** are answers of their own, each naming what it is about: `NotInGit`, `UnknownQuestion(name)`,
`UnknownArgument(name)`, `MissingArgument(name)`, `BadValue(name, text)`, `Unknown(name)`, `Ambiguous(places)`,
`Outside(text)`, `NotThere(path)`, `NotADeclaration(name)`, `NothingLike(name)`, `DeclaresNothing(path)`, `Blank`,
`NoModel` (says `init` gets it), `Failed(part, why)`, `Unreadable(index file)`.

## Decided

- `init` makes `arch/` of the repository as found, also where `arch/` holds other things: from then it has an index.
- Notes come along whenever an index in `arch/` is opened and the cache holds the index of the same root; then
  that index is removed. A note equal to one there is not added twice.
- An index file the store cannot open, other than an empty one, is an error, so no note is lost in silence.
- Code and files shown are the store's, as of the last refresh, so one answer is of one state of the code.
- The index's own files are its file and those the Store keeps beside it; `arch/.gitignore` is a file of the code.
- A change wakes the Watcher unless it is in `.git` or of the index's own files; a change of `arch/arch.spec`
  wakes it and makes it open the index where it now is.
- Whether the code was read again is in each answer's JSON (`read`), not its text.
- `find` matches simple names; "just so" is equal case aside, and a pattern with `*` has none just so; of none, a
  name with `.` or `:` is looked up as a Subject, with its errors.
- `like` without the model is `NoModel`; of a file, `NotADeclaration`; kinds are the Reader's, function and method
  counting as one.
- `outline` takes a file's path; one not there, or that declares nothing, is an error that names it. A directory
  outside the root is `Outside` for every question.
- Of a file, `callers`, `callees`, `impact` are those of all it declares, without uses inside it.
- `explore` tells each pair of uses once, at its first place, certain uses only, never a symbol with itself; what
  is in one whose code was given is not listed again; one that had no room is not given whole, and what is in it is
  listed with its own code.
- A given file that is a test is itself affected, certain.
- The watched directory is the root; change paths are relative to it.
