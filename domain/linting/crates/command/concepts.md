# The commands: concepts

This crate is a front desk. Callers ask at the desk, and the architecture below does the work. The desk has one
menu (the commands). It takes an order (a request), asks the architecture, and hands back an answer or a failure.
Two kinds of callers use the same menu: a person at the command line, and an agent through its server.

The architecture below is not designed here. It gives these:

- `Path`: a path from the repository's root. `Cache`: the cache of what was fetched, given by the caller.
- `Repository`: its root, its three spec files, its `Spec`, its `Lock` and what was accepted. It can be found from a
  directory, in `arch/` or where a spec was kept before 0.1.4. It can be asked whether it `has(path)`, whether its
  lock is current, for its last lock, for its `Project`, to judge (`check(programs)` gives `Finding`s and the rules
  not asked), to accept or forget what was found, to write a spec with its lock, and to move an old spec into
  `arch/`. `Repository::root_from(dir)` gives the root a new spec begins at.
- `Spec`: its text, its `Layer`s, the modules it names (each an address with a name and a version), and the checks
  of no layer. It can name a module, replace an address, and give its one form, each as new text. The spec
  language's own words, and the points of them, are `Spec`'s too.
- `Lock::of(text, release, cache, trust)`: the lock a text must have. `trust` is `Known` (the last lock and the
  catalog) or `Nothing`. A module that cannot be had is an error.
- `Project`: the files, and for each its `Placement` (its layer chain with instances, whether ignored, whether a
  test), its lines and whether a language reads it; its uses and its `Import`s; the files and instances of a layer.
  `place(path)` places a path that need not be there.
- `Layer`: name, paths, level, what it describes, inner layers, its `within` and `to` checks as written, and its
  place in the spec. `Finding`: path, line, rule, message, hint, place in the spec, and its standing: `New`, `Known`
  or `Excepted`.
- `Import`: its name, its first part, whether it begins from the package or the file itself, and where it was found:
  `Here`, `Manifest`, `Package(name)` (known only to be of that package here) or `Nowhere`.
- `Release`: `Of(catalog)` or `Handmade`. Of a catalog it gives the entries (subject, name, is), a name's words, its
  example, its address, the version, whether it owns an address, what named modules need, and the spec `init`
  writes. `check_example(spec)` judges an example below.

This crate does not place, check, lock, accept or fetch. It asks for each.

## Decided where the requirements leave it open

- Every finding has a path. A finding about the whole repository has the root `.`, so every check keeps it.
- With no paths, `check` checks `.`. A written path is joined to the caller's directory, and its `.` and `..` are
  removed. Links are not followed. An absolute path is fine if it is inside the repository. A path is there when
  the repository has a file or a directory at it.
- `init` begins the spec at `Repository::root_from(dir)`, and fails `Exists` if a spec is there.
- In overview and gaps, ignored files are only counted ("not looked at"). They have no size, no use and no gap. The
  spec's three files are in the overview (`arch (3 files)`) but in no gap. Neither kind keeps a directory from
  standing for the rest of its files, and the root never stands for its files. A layer path that only ignored files
  are in is a path no file is in.
- The files in no layer, in the overview, go most first, as any tally does.
- A layer's size counts every file in it, its inner layers' files too. A layer with no file has no size said. A use
  between a layer and a layer inside it is within one layer, so it is told nowhere. A layer is named by its names
  from the outermost, joined with `/`. A layer's uses go in the spec's order.
- `place` needs some lock but not a current one. Every other command that needs the lock needs it to be current for
  the spec as it is written.
- What `init`, `add`, `fmt` and `upgrade` write is locked before anything is written, so a module that cannot be had
  leaves the repository as it was. `upgrade` checks the lock before it moves anything. It counts the addresses it
  rewrote. `add` writes nothing when it adds nothing.
- Without a release, `init`, `add` and `upgrade` fail with `a program built by hand has no release`. `catalog`
  answers this well.
- `add` says ``arch.spec names `x` now`` for each name it added, and `arch.spec names that already` once, when it
  added none.
- `accept` accepts the new and known findings; excepted ones are the spec's, not accepted. The count is of those.
- A name of the gaps is counted once for each import of it. Plain lines go in the spec's order, entries by path.
  Sections of layers with inner layers go in the spec's order, outermost first.
- `describe` fails as a whole if one name can be read neither from the spec nor from the release. A name that is
  nothing at all is an answer, not a failure.
- Only place, check, catalog, describe and add have JSON of their own. Every other command's JSON is its text as a
  JSON string.
- `--max 0` is allowed: each section then shows only `and n more`.
- Only accept, forget, upgrade and lock with update are refused to an agent. A refusal names what was asked:
  `` `lock --update` is for the person to decide: ask them ``.
- A failure is printed as its text on standard error, with or without `--json`.

## 1. The concepts

**Primitives** (values with no parts)

- `Ending`: a file's ending, from its last dot (`.ts`), or its whole name if it has no dot (`Makefile`). Two endings
  are equal only when their text is equal.
- `Top`: where a file is at the repository's top: a top directory (`arch`), or `Root` (`the root itself`).
- `Programs`: `Run` or `Skip`, whether rules that run programs are asked.
- `Max`: how many lines a section may show. Default 100.
- `Outcome`: `Well`, or `Found` (a check with a new finding).
- `Form`: `Text` or `Json`, how a person wants an answer printed.
- `Parameter`: one argument of a command (`paths`, `names`, `path`, `max`, `no_run`, `update`). It holds its name, its
  shape (`Paths`, `Names`, `Path`, `Count` or `Flag`), and whether setting it is a decision. The command line
  spells its name with dashes (`--no-run`).

**Values made of those**

- `Tally<K>`: how many there are of each `K`. It owns the one order of counts: most first, and by name when as many.
  It can be asked to `add(k)`, for its counts `in_order()`, and for its `line()` (`3 .md, 1 Makefile`).
- `Size`: how large a layer is: `One{files, lines?}`, or `Many{instances, files, lines?}` for a layer with a path of
  `*` (`3 of them, 12 files`). `Size::of(files, instances)` counts lines only of files a language reads, and has no
  `lines` when none is.
- `Dependency`: one layer using another, told where their files' layers part. Only `between(from chain, to chain)`
  makes one. It gives none when either chain is empty, or when one chain ends before they part.
- `Paths`: the paths a check was asked about. It answers `touches(path)`: is the path under one of them, or one of
  them under it?
- `Entry`: one item of a file section: `Directory(path, Tally<Ending>)` (`new/: 2 .ts, 1 .sql`) or `File(path)`
  (`a.sh`). `Entry::fold(chosen, all)` gives the entries for the chosen files, by path: the largest directories, not
  the root, whose files in `all` are all chosen, and each other chosen file.
- `Section`: a titled list of lines in a gaps answer, in the order made. It answers `cut(max)` (the first lines, then
  `and n more`) and `empty()`.
- `Command`: one of the thirteen items on the menu. It holds its name, one line of what it does, its `Parameter`s,
  and whether it is a decision (accept, forget, upgrade). Both the command line's grammar and the agent's tools are
  read from this one declaration.

**The order, the failure and the answers**

- `Request`: one command with its arguments, filled in, one case per command: `Check{written, programs}`,
  `Gaps{max}`, `Place{written}`, `Describe{names}`, `Add{names}`, `Lock{update}`, and the other seven with no
  arguments. It answers `command()`, and `decision()`: what of it is for the person to decide, as said (`accept`,
  `lock --update`), or none.
- `Failure`: why there is no answer, one case each, with its own text:
  - `NoSpec`: `there is no arch.spec here or above: linter init begins one`
  - `Exists(path)`: `there is an arch.spec already: arch/arch.spec`
  - `NotLocked`: `arch.spec is not locked as it is: linter lock`
  - `Outside(written)`: `../x is outside the repository`
  - `Missing(path)`: `there is no low/x.py`
  - `Unknown(name)`: ``no rule or language is called `x` ``
  - `Handmade`: `a program built by hand has no release`
  - `Refused(what)`: `` `accept` is for the person to decide: ask them ``
  - `Usage(what)`: what was wrong, then the command's usage line
  - `Below(error)`: an error of the architecture, as it is
- `Answer`: what a command gives back. Each answers `text()`, `json()` and `outcome()`. The outcome is `Well` but for
  a `Report`; the JSON is the text as a string but for the kinds that say otherwise. Its kinds are in `answer`:
  - `Overview`: the spec's layers as nested, with a `SizeMap` (layer to `Size`), `Dependencies` (answering `of(layer)`,
    the layers it uses), the files in no layer as a `Tally<Top>`, and how many files are ignored.
  - `Where`: where a file would be: its path, its `Note` (`Ignored`, `Test`, or none), its layers outermost first
    (each with its instance and its `within` and `to` checks), and the checks of no layer. JSON: `path`, `layers`,
    `everywhere`, `note`.
  - `Report`: what a check kept: its new, known and excepted findings, and the rules not asked. Its outcome is
    `Found` when a finding is new. JSON: `findings`, `known`, `excepted`, `unasked`.
  - `Gaps`: the sections that are not empty, each cut; with none, `nothing: arch.spec has a place for all`.
  - `Listing`: the release's catalog told, one line per entry (`subject`, `name`, `is`); or, without a release, that
    a program built by hand has none.
  - `Descriptions`: one `Description` per name, in the order asked. A `Description` is what is said of one name, one
    of these cases:
    - `Named{about, example?}`: the spec names it, and these are its own words; `arch.spec` is this too.
    - `Offered{about, example?}`: the release's words, with `to have it: linter add x`.
    - `Unread{about, why, example?}`: the spec names it but it cannot be read; the release's words, with `this is the
      release's: what the spec names could not be read: why`.
    - `Word{points}`: a word of arch.spec, with the points of its saying that name it.
    - `Nothing`: ``no rule or language, and no word of arch.spec, is called `x` ``.

    An `Example` is the release's spec for it and what checking it finds. JSON: each `name`, `about`, `example`
    (`spec`, `findings`), `note`.
  - `Added`: what `add` did: the names `added`, whether it `locked`, the names `lacking`, and the added names that
    are `idle`.
  - `Message(text)`: the answer of init, lock, fmt, accept, forget and upgrade.

**Where the caller is, and who the caller is**

- `Workdir`: the caller's directory within the root found from it. It answers `path(written)` (a `Path`, or
  `Outside`), `root()`, `repository()` (or `NoSpec`), and `locked()` (the repository when its lock is current, or
  `NotLocked`).
- `Caller`: the one who asks. Its kinds are in `caller`:
  - `Person{form}`: reads words into a `Request`; `programs` is `Run` unless `--no-run`. It prints the text or the
    JSON and exits 0 when well, 1 when found, 2 on a failure.
  - `Agent`: is offered only the commands and parameters that are not decisions. It reads JSON into a `Request`;
    `programs` is `Skip` unless `no_run: false`. A request with a decision is refused. It gives the agent the text.

**Processes (verbs)**

- One verb per command: `init`, `overview`, `place`, `check`, `gaps`, `catalog`, `describe`, `add`, `lock`, `fmt`,
  `accept`, `forget`, `upgrade`. Each takes its arguments and what it needs of the `Workdir`, the `Release` and the
  `Cache`, and gives one `Answer` or a `Failure`.
- `Gap`: one kind of what is left to describe, in a closed list: `Unplaced`, `Unnested(layer)`, `Undescribed`,
  `Unchecked`, `Unmatched`, `Unread`, `Unresolved`, `Unlocated`. Each has its title, and gives its lines of a locked
  repository and the files that may have gaps.
- `run(request, workdir, release, cache)` hands the request to its verb.

## 2. How the smaller make the larger

```
Ending ─→ Tally ─→ Entry ─→ Section ─→ Gaps ──────────────────────────────┐
Layer* ─→ Dependency ─→ Dependencies ┐                                    │
files*, Layer* ─→ Size ─→ SizeMap ───┼─→ Overview ←─ Tally<Top> ──────────┤
Path* ─→ Paths                       │   Finding* ─→ Report ──────────────┤
Parameter ─→ Command ─→ Request ←─ Programs, Max                          ├─→ Answer
Placement* ─→ Where;  catalog* ─→ Listing;  Example, Description ─→ Descriptions; Added; Message ┘
Repository*, Path* ─→ Workdir
Gap ─→ gaps;  Request, Workdir, Release*, Cache* ─→ verbs ─→ run ─→ Person | Agent   (* = from below)
```

## 3. The order

| Layer | Concepts | Uses |
|-------|----------|------|
| 0 below | Path, Cache, Repository, Spec, Lock, Project, Layer, Placement, Finding, Import, Release | — |
| 1 primitives | Ending, Top, Programs, Max, Outcome, Form, Parameter | — |
| 2 values | Tally, Size, Dependency, Paths, Entry, Section, Command | 0, 1 |
| 3 | Request, Failure, `answer` (Answer and its kinds) | 0–2 |
| 4 | Workdir | 0, 3 (Failure) |
| 5 `commands` | the thirteen verbs, `Gap`, `run` | 0–4 |
| 6 `caller` | Person, Agent | 1–5 |

Every need, and none goes up or around:

- `Tally` needs nothing; `Entry` needs `Tally`, `Ending` and `Path`; `Section` needs `Max`; `Size`, `Dependency`
  and `Paths` need only what is below; `Command` needs `Parameter`.
- `Request` needs `Command`, `Parameter`, `Programs` and `Max`. `Failure` needs `Path`. The answers need the values
  and what is below, and nothing of `Request` or `Failure`.
- `Workdir` needs `Repository`, `Path` and `Failure`.
- `Gap` needs `Section`, `Entry`, `Tally` and what is below. The verbs need `Workdir`, the answers, `Failure` and
  `Gap`. `run` needs `Request` and the verbs.
- `Person` and `Agent` need `Command`, `Request`, `run`, `Answer`, `Failure` and `Form`.

Values know nothing of who uses them: `Section` does not know the gaps, `Paths` does not know findings, `Command`
does not know callers. How programs default is the caller's, which sets them as it reads. Answers do not know their
verbs, and delivery is the caller's: an answer only has text, JSON and an outcome.

Layers 1 and 2 are files at the crate's root, one per concept. `request`, `failure` and `workdir` are files;
`answer`, `commands` (with `commands/gaps/`, one file per `Gap`) and `caller` are modules.

## 4. Main flows

```
person(words, dir, release, cache):
  request, form ← Person.read(words, Command.all)      -- Usage on bad words
  answer ← run(request, Workdir.from(dir), release, cache)
  on failure f: print f.text to standard error; exit 2
  print (form is Json ? answer.json : answer.text)
  exit (answer.outcome is Well ? 0 : 1)

agent(tool, arguments, dir, release, cache):
  request ← Agent.read(tool, arguments, Command.all)   -- Usage on bad arguments
  if request.decision is d: give Refused(d).text
  give run(request, Workdir.from(dir), release, cache).text, or the failure's text

check(written, programs):
  repo ← workdir.locked()                              -- NoSpec | NotLocked
  paths ← Paths(for w in (written or ["."]):
                  p ← workdir.path(w); repo.has(p) or Missing(p))
  judged ← repo.check(programs)
  kept ← judged.findings where f.path is repo.spec_path or paths.touches(f.path)
  Report(kept by standing, judged.unasked)

overview():
  repo ← workdir.locked(); project ← repo.project(); spec ← repo.spec
  dependencies ← for each use u of project where not project.placement(u.from).test:
                   Dependency.between(project.placement(u.from).chain, project.placement(u.to).chain)
  sizes ← for each layer l of spec with project.files_in(l):
            Size.of(project.files_in(l), project.instances(l))
  unplaced ← Tally of Top(f) for each file f, not ignored, whose chain is empty
  Overview(spec.layers, sizes, dependencies, unplaced, project.ignored.count)

gaps(max):
  repo ← workdir.locked(); project ← repo.project(); spec ← repo.spec
  open ← project.files − project.ignored − repo.spec_files
  kinds ← [Unplaced] + [Unnested(l) for each l of spec, outermost first, with inner layers]
          + [Undescribed, Unchecked, Unmatched, Unread, Unresolved, Unlocated]
  sections ← for g in kinds: Section(g.title, g.lines(repo, open))
  Gaps(sections not empty, each cut(max))

  Unplaced.lines:      Entry.fold(files of open with an empty chain, open)
  Unnested(l).lines:   Entry.fold(files of open in l and in none of l's inner layers, open)
  Undescribed.lines:   "name (arch.spec:n)" of each layer with no describe, or with no level of its own or around it
  Unchecked.lines:     the same, of each layer with no check of its own nor in a layer inside it
  Unmatched.lines:     "name paths (arch.spec:n)" of each layer, with its paths no file of open is in
  Unread.lines:        Tally of endings of files of open no language reads; its line, if any
  Unresolved.lines:    Tally of (i.begins_here ? i.name : i.first_part) of imports i found Nowhere, as "x (n)"
  Unlocated.lines:     Tally of the package of imports found as Package(name), as "x (n)"

place(written):
  repo ← workdir.repository(); lock ← repo.last_lock()   -- NotLocked if never locked
  p ← workdir.path(written)
  placement ← repo.project(lock).place(p)
  note ← placement.ignored ? Ignored : placement.test ? Test : none
  Where(p, note, each layer of placement.chain with its instance, within and to checks,
        repo.spec.checks_everywhere)

catalog():
  release is Handmade → Listing(none); else Listing(release.catalog.entries)

describe(names):
  repo ← workdir.repository(), or none                  -- works with no spec
  for n in names:
    example ← release.example(n) → Example(spec, release.check_example(spec)), or none
    n is "arch.spec"                → Named(Spec.language_words, example)
    repo and repo.spec.names(n)     → words ← repo.spec.module(n).words(cache)
                                      read: Named(words, example)
                                      unreadable(why): release.words(n) → Unread(words, why, example),
                                                       else Failure Below(why)
    release.has(n)                  → Offered(release.words(n), example)
    Spec.language_points(n) not empty → Word(those points)
    else                            → Nothing
  Descriptions(the descriptions)

add(names):
  release is Handmade → Handmade
  repo ← workdir.repository()
  each n: release.has(n), else Unknown(n)              -- nothing written yet
  was_locked ← repo.lock_is_current()
  text, added ← repo.spec.text, []
  each n not named by text: text ← text.name(release.address(n)); added += n
  if added not empty:
    lock ← was_locked ? Lock.of(text, release, cache, Known) : repo.lock
    repo.write(text, lock)
  lacking ← release.needs(added) not named by text
  idle ← added that no check of text uses
  Added(added, was_locked, lacking, idle)

lock(update):
  repo ← workdir.repository()
  repo.write_lock(Lock.of(repo.spec.text, release, cache, update ? Nothing : Known))
  Message("locked")

fmt():
  repo ← workdir.repository(); formed ← repo.spec.formed()
  formed is repo.spec.text → Message("it is written so already")
  repo.write(formed, Lock.of(formed, release, cache, Known))
  Message("written in its form, and locked")

init():
  release is Handmade → Handmade
  root ← workdir.root(); root has a spec → Exists
  text ← release.first_spec
  lock ← Lock.of(text, release, cache, Known)          -- one that cannot be had stops here
  Repository.begin(root, text, lock); Message(text)

accept():
  repo ← workdir.locked(); n ← repo.accept(repo.check(Run))
  Message("{n} problems are accepted")

forget():
  repo ← workdir.locked(); n ← repo.forget_unfound(repo.check(Run))
  Message("{n} problems are still accepted")

upgrade():
  release is Handmade → Handmade
  repo ← workdir.locked()                              -- before anything moves
  text, rewritten, notes ← repo.spec.text, 0, []
  each address a of text where release.owns(a) and a.version ≠ release.version:
    release.has(a.name) ? (text ← text.replace(a, release.address(a.name)); rewritten += 1)
                        : notes += "{release.version} has no {a.file}: {a} stays"
  lock ← Lock.of(text, release, cache, Known)          -- before anything is written
  moved ← repo.is_before_arch(); if moved: repo.move_into_arch()
  repo.write(text, lock)
  Message(notes, "{rewritten} of {release.version} now, and locked",
          moved ? "it is in arch/ now, with what is beside it")
```

## 5. Where the cases differ

- **Commands.** Every command has a `Command` declaration, a `Request` case, a verb file in `commands/`, and an
  answer kind. The lock test (`workdir.locked()`), the failures and the answer's three questions are written once. A
  new command is one declaration, one request case, one verb file, and an answer kind there is or a new file in
  `answer/`; `run` gains one line. Callers do not change: both read the new declaration.
- **Callers.** Both read a `Request` from the same declarations and deliver an `Answer`. They differ in what they
  read (words or JSON), in how programs default, in whether they refuse decisions, and in how they deliver. A third
  caller is one more file in `caller/`.
- **Answers.** Every answer has `text()`, `json()` and `outcome()`. Only `Report` can be `Found`. The JSON is the
  answer's own data, never wrapped; the kinds with none give their text.
- **Gaps.** Each `Gap` is a file in `commands/gaps/`, with its title and its lines. File gaps use `Entry::fold`;
  counted gaps use a `Tally`. `Section` owns the cut. A new gap is one file and its place in the list in `gaps`.
- **Descriptions.** A `Description` is one case of five, each holding what it needs. Its case decides the line
  added to the text and the `note` of the JSON.
- **Failures.** Each failure is one case with its own text. A new one is one case. The exit code 2 does not depend
  on which failure it is.
