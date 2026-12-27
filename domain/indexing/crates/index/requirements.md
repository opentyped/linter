# What the index must do

It answers questions about the code of one repository: what is declared where, what uses what, and what was
noted on it. It keeps what it read, so that answers are quick, and it is never behind the code. Who asks: the
search command, the agent's tool server, the architects' command and the architects.

## What it is given

- The directory where who asks is. Paths in a question are of there: `../bank.py`, `.`.
- The cache: what was fetched, known by its SHA-256, and room for indexes that have no place in a repository.
- From Git, the files of the repository, tracked or not, and none that Git ignores; of each, its size and when it
  was written last.
- From the packages below: the code read into what is declared and what uses what, with the texts and the names
  written in it; and a store that keeps all that and the notes, and finds by words and by meaning.
- The model that finds by meaning: a name, and three parts (its vectors, how a text is cut into pieces, how the two
  are used), each with an address to fetch it from and its SHA-256.
- A question, as below. Who asks gives its arguments on a command line or as a tool's: each question and argument
  says what it is for, and an argument it does not know is an error that names it (`nam`).
- To watch: what changes on disk, and someone to tell, who says whether to go on.

## Where it is

- The repository is the nearest directory, from where who asks up to the top of its Git repository, that has
  `arch/arch.spec` or an index in `arch/`; else that top. In no Git repository there is none, and it says so.
- Its index is kept in `arch/` when one of those is there; else in the cache, one for each repository by its path.
  A directory `arch/` of other things (`arch/arm/notes.txt`) is no place for it, and nothing is written there.
- To begin (`init`), the index is kept in `arch/`, and the model is fetched first: when it cannot be, there is no
  index. Otherwise nothing is fetched: meaning is searched only when all three parts are in the cache.
  A running server must switch to word search when a part disappears, even after loading the model.
  A corrupted part detected during loading must report how to repair the cache. Never retry over the
  network during a query.
- Beside its index it writes a `.gitignore` that hides it from Git, unless there is one: that one stays as it is.
  Beside those it writes nothing there.
- The index is no file of the code, also where Git was not told so: `files arch` lists `arch/.gitignore` and
  `arch/arch.spec`, and not it.
- Both `linter init` and first search after creating `arch/arch.spec` carry cached notes into a new
  `arch/arch.db`. Repeating initialization preserves local edits.
- Who keeps it open can ask whether it is still where it would be opened now; once `arch/arch.spec` is written, it
  is not, and is opened again.

## Being as the code is

- Check file paths, identity, size and timestamps before answering. Rebuild when this metadata, the linter
  version, embedded definitions, active unpinned local package readers or model availability change.
  A change outside the repository is detected on refresh and need not wake a native file watch.
- Keep declaration IDs stable across every lookup in one CLI or MCP answer. Concurrent answers
  can share a generation. A rebuild waits until those answers finish.
- List files again after acquiring the writer lock. Compare inputs again after reading. Retry once if they
  changed. If both reads are unstable, return `aborted` and preserve the last published snapshot.
  Report whether the index rebuilt.
- Of several programs that open it or bring it up to date at once, one reads the code, and the others wait for what
  it finds: eight that ask at once all answer, also when the index there is an empty file.
- With the model there, what is read is also kept by what it means, under the model's name.
- An active watcher retries an aborted refresh after the changes settle, even if no new event arrives.
  Other errors propagate. Notify the listener only after publishing a new snapshot.
- Refresh when watching begins. Group events until 200 ms of quiet or one second from the first event.
  Ignore Git metadata and index files. Recheck on rescan requests, pathless events and watcher errors.
  Keep at most one pending refresh while indexing. Stop when the listener requests it or the event channel closes.

## The questions

A name may be a path (the file); a name, `save`; a name in what holds it, as any language writes it: `One.run`,
`One::run`; `two.py:One.run`; or a path and a line, `two.py:2`. A name in a holder is what its whole name ends in:
`ne.run` is not `One.run`. What is called so by nothing is an error; two that cannot be told apart are an error
that lists each, to be asked for by its line.

Each answer is structured, to be given as JSON, and has a text. A place is a line, `bank.py:1  pub function
save(amount)`; an answer of none says `nothing`. Uses that are certain come first; then, after `maybe, by the name
alone:`, where its name is written and what is meant is not known (`bank.pay()` of a value nobody types), without
those that are certain.

- **explore** (a question, 12): what is most about it, by file, the files by their first, each file in its order.
  Of each: its place, its notes, how many use it, how many more may. Code is given of each that is whole: under 60
  lines, or holding none of the others; what is in one given whole is not given again, and a large class is told
  by what is in it. All code is at most 24 000 characters: one that does not fit says `there is no room for its
  code: \`show\` it`, and a smaller one after it still has its own. Under `## how it hangs together`, each use of
  one of them by another, or by what is in it, once, in order: `pay uses save at bank.py:8`.
- **about** (a question, 12): what is about it, the most first. Of none, both say to ask in other words.
- **find** (a name, 30): what is called so, case aside (`über` finds `Über`); `*` is any text, else a part of the
  name will do. What is called just so first, then the most used, then as declared. More than asked for: the first
  ones, and that there are more. Of none, a name with `.` or `:` is looked up as above.
- **like** (a name, 12): what is like it by its code: of its kind (functions and methods are one kind), not itself,
  nor what holds it or is in it. Of none, an error.
- **show** (a name): its place, its notes, its code with line numbers (none of a file), then what uses it and what
  it uses. Its code comes before what uses it.
- **outline** (a file): what it declares. Of none, an error.
- **files** (a directory, else where who asks is): the files under it, by path.
- **callers** (a name): each place it is used, also two in one: `bank.py:8  method pay`.
- **callees** (a name): what it uses: where that is declared and what it is, or the package it is of, or the
  language's own library. What is none of those is left out. Nothing is a maybe here.
- **impact** (a name, depth 3): what is known to use it, and what uses that, to that depth; each once, at its
  nearest step, the nearest first. It begins `a change goes to 5: 3 at step 1, 2 at step 2`, or says nothing is
  known to use it; then the maybes of the thing itself.
- **affected** (files): the tests that reach them, certain; then those that may, by calls of a name alone. A test is
  a file of tests, or one with a test in it. A file that is not there is an error that names it: `tow.py`.
- **unused** (a directory, else where who asks is): what is declared, outside tests, that nothing uses and whose name
  is written nowhere else, as the store judges it.
- **note** (a name, a text, who): a blank text is an error. A note is of the file and of the whole name in it: on
  `One.run` it is not on `Two.run`. It stays when the code moves: after lines are added above `save`, `show` still
  has it. Who is `me` from a command line, `an agent` from a tool. It says what it was noted on.
- **notes** (a directory, else where who asks is): every note on a file under it, as agents ask for the notes of
  one package: what of (`two.py:One.run`), who, what, and whether that is there no more by that name: after `One`
  is renamed `Uno`, `(it is there no more)`.
- **status**: where it is, how many files, how many of them tests, the languages and how many files each, how much
  is declared, and whether it searches by meaning; if not, that `init` gets the model.

Notes on a file are all that is noted in it; notes on what is in it are those of its whole name: `ada on save:
rounds down`, and `ada: …` on the file.

Beside answers, its users have of it the repository's root, and the store as it is when last brought up to date:
the architects read and forget notes by who wrote them, and the code files under a directory, from it.

## What is not required

Nobody asks it, from outside, to search by a question apart from the questions above, or whether the model is
there apart from `status`: those are not to be offered.
