# The concepts of `arch`

A repository as the linter holds it: its spec, the lock of that spec, what was accepted, the project read for it,
and what a check finds. Designed from `requirements.md` alone.

## 1. The concepts

Given from outside, and not designed here: the disk; Git's `Worktree` (the top of the repository a directory is in,
and the files below a directory); the `Cache`, which keeps bytes by `Digest` (`get(digest)`) and fetches an address
when asked (`fetch(address)`, which keeps what it fetched; this package never opens the network itself); and the
packages below: the spec's reader and formatter, a language's `Definition`, a rule's module, the code graph, and
`run`, which runs rules over a project.

### Values

- **Digest**: a SHA-256. Alone answers whether two contents are the same. `Digest::of(bytes)`.
- **Address**: the `https://` location of a module. Alone answers how a module is named from outside.
- **Path**: a file or directory of the repository, from its root, `/` between parts.
- **Location**: where a module is, an `Address` or a `Path`. Alone answers whether a module is locked: only an
  address is.
- **Name**: what a rule or language is called, as written.
- **Version**: the version of a release, `v0.1.4`.
- **Subject**: what a catalog entry is about: architecture, code, files, tool, language.
- **Description**: what a module or entry says of itself. Asked: `summary(name)`: the text, with a leading
  `` `name`: `` passed over, up to the first period followed by a space, a line break or the end; line breaks as
  spaces; the period dropped.
- **Example**: a spec and what it finds, as an entry of the catalog shows it.
- **Trust**: `Trusted` or `Untrusted`: whether rules that run programs may run.
- **Origin**: who says a problem: `Rule(Name)`, `Allowance(Name)` (a comment that lets that rule off without saying
  why), `Parse`, `Spec`, `Accepted`. Asked: `acceptable()`, true of `Rule` only; `rule()`, the rule it is of or
  about, for `Rule` and `Allowance`.
- **Problem**: one thing wrong: an `Origin`, a `Path`, a message, perhaps a hint. It has no line: a problem that
  moved is the same problem. Two are the same when their origin, path and message are.
- **Finding**: a `Problem` where it was found, at a line. Asked: `problem()`.

### Entities

- **File**: one of the three files a repository keeps. Asked: `exists()`; `read()`, which is `Text | Absent |
  Unreadable(path, why)`; `write(text)`, which makes `arch/` first when it is not there.
- **Repository**: the directory that holds `arch/`. Answers for where its three files are. Holds its root. Asked:
  `root()`, `spec()`, `lock()`, `accepted()`, each of the last three a `File`. Found by `Repository::find(here)`,
  which is `Here(Repository) | Outdated(directory) | Nowhere(here)` (section 4).
- **Catalog**: the release built into the program: `Release(Version, Entries)`, `ByHand`, `NoCatalog(why)` or
  `BadDefinition(name, why)`. Answers for what this release offers. Asked: `version()`, `entries()`, each of
  which only a release answers; `ByHand` says `this program was built by hand, and knows no release:
  https://github.com/opentyped/linter/releases has those that do`, `NoCatalog` says `is no catalog`,
  `BadDefinition` names the language. Asked also `digest(address)`: the release's digest of an address, when it
  was built with one; `ByHand`, `NoCatalog` and `BadDefinition` know none.
- **Entry**: a rule or language of the catalog. Holds `Name`, `Kind` (section 5), `Description`, `Example`,
  `Address`, and a `Digest` when the release was built with it. Asked: `subject()`; `line()`, the line that names
  it in a spec; `summary()`, its description's `summary(name)`.
- **Spec**: the text of `arch/arch.spec` and what the reader below made of it. Answers for what the person declared.
  Made `Spec::strict(text)`, where a check that names an undeclared rule is an error at its line, or
  `Spec::lenient(text)`, where it is not. Asked: `text()`; `languages()`, their `Location`s in order; `rules()`,
  each a `Name` with its `Location`, in order; `rule(name)`, its `Location` or none; `addresses()`;
  `ignores(path)`; `is_test(path)`; `find_architects()`; `find_undeclared_checks()`; `find_unused_rules()`;
  `formatted()`; `with_lines(lines)`; `readdressed(from → to)`. Each change gives new text, and never writes.
- **Lock**: the digests a spec was last fixed with. Answers for whether a text, or a module, is what was locked.
  Holds the spec's `Digest` and a map `Address → Digest`. Asked: `covers(text)`, `Fresh | Stale`;
  `digest(address)`, `Digest | NotLocked(address)`; `text()`. Made by `Lock::parse(text)`, which reads back what
  `text()` wrote and is an error naming `arch/arch.lock` for anything else.
- **Module**: the bytes at a `Location`, as locked. Answers for the bytes being the ones meant. Made by
  `Module::load(location, lock or none, cache, repository)`, which is `Module | NotLocked(address) |
  Unfetched(address, why) | Altered(address) | Unreadable(path, why)`.
- **Language**: a language the spec names, with its `Definition` read from its module. Made by
  `Language::of(location, module)`, an error naming the location when the definition does not read. Asked:
  `name()`, `location()`, `description()`, `reads(path)` (by its endings), `marks(directory)` (installed: by the
  directory's name, or a file in it on disk), `joins_directory(path)` (`api.rs` with `api/`).
- **Rule**: a rule the spec names, with its module loaded. Made by `Rule::of(name, location, module)`. Asked:
  `name()`, `location()`, `description()`, `runs_programs()`.
- **Project**: what was read for one check: its root, its `Spec`, its code (the graph below), its untracked files.
  Answers for the map the page shows. Made only by `read` (section 4). Asked: `spec()`.
- **Obstacle**: what stops a project being read: `Inner(directory)` or `Installed(directory, files)`. Each says its
  own message and how to mend it.
- **Judgment**: what checking against what was accepted gives. Answers for what the person must still do. Holds the
  findings `known`, the findings `new`, the problems of the spec and of `arch/arch.accepted`, and the rules not
  asked. Asked: `add(problem)`.

### Collections, maps and indexes

- **Files**: the files Git lists below a directory, each a `Path`, tracked (ignored or not) or that it would add,
  each known untracked or not, and each repository inside as one entry. Made from the `Worktree`. Asked: `paths()`,
  `untracked()`, `inner()`, `without(paths the spec ignores)`, `directories()` (those holding a file, outermost
  first), `count_inside(directory)`.
- **Entries**: the catalog's entries, in order. `get_by_name(name)` (exact; `Unknown(name)`), `get_by_address`,
  `find_by_endings(paths)` (the languages whose endings a path has, in the catalog's order).
- **Languages**: the spec's languages, in its order. Made by `Languages::load(locations, lock or none, cache,
  repository)`. Asked: `get_by_name(name)`, `first_reading(path)` (`Language` or none), `any_marks(directory)`.
- **Rules**: the spec's rules, in its order. Made by `Rules::load(declarations, lock or none, cache, repository)`.
  Asked: `find_running_programs()`; `split(trust)` into those asked and those not: trusted, all are asked;
  untrusted, those that run programs are not.
- **Obstacles**: those that stop one reading. Tells every inner repository first; then the installed directories
  by path, at most ten, then `and N more`, and the mending once, with the first directory told.
- **Findings**: what one check found, a list of `Finding`, with the `Rules` not asked. Made by
  `Findings::of(found, not_asked)`, which keeps no finding whose origin's `rule()` was not asked. Asked: `list()`,
  `not_asked()`, `was_asked(origin)`.
- **Accepted**: the map `Problem → how often`, kept in `arch/arch.accepted`. Answers for what is known already.
  Asked: `count()` (each problem as often as it was accepted), `judge(findings)`, `accept(findings)`,
  `forget(findings)`, `text()`. Made by `Accepted::parse(text)`; absent, it is empty.

### Relations

A spec's check names a rule by `Name`: `Spec` alone answers which are undeclared or unused. A file belongs to the
first `Language` of the spec whose endings it has. A `Finding` has one `Problem`; an accepted `Problem` is taken by
at most as many findings as it counts. A `Language` and a `Rule` each have one `Module`; a `Module` is at one
`Location`.

What each needs, and nothing else:

| concept | needs |
|---|---|
| Digest, Address, Path, Name, Version, Subject, Description, Example, Trust | nothing |
| Location | Address, Path |
| Origin | Name |
| Problem | Origin, Path |
| Finding | Problem |
| File | Path, the disk |
| Repository | File, the disk, the Worktree |
| Files | Path, the Worktree |
| Entry | Name, Subject, Description, Example, Address, Digest, a Definition below |
| Entries | Entry, Path |
| Catalog | Version, Entries, Digest, Address |
| Spec | Name, Location, Path, the reader below |
| Lock | Digest, Address |
| Module | Location, Lock, Digest, Repository, the Cache |
| Language, Languages | Module, Path, a Definition below, the disk |
| Rule, Rules | Module, Name, Trust, a rule's module below |
| Obstacle, Obstacles | Path |
| Project | Repository, Spec, Languages, Files, the graph below |
| Findings | Finding, Rules |
| Accepted | Problem, Findings, Judgment |
| Judgment | Finding, Problem, Rules |

### Processes

`upgrade`, `begin`, `take`, `lock`, `read`, `check`, `judge`, `accept`, `forget`, `add`, `readdress`, `format`,
`describe`, `place`, `architects`. Each is a function, written in section 4. None is a fixpoint: finding the
repository walks up a finite chain of directories, and stops at the top of Git, or of the disk.

## 2. How the smaller make the larger

```
Judgment
├── Finding ── Problem ── Origin · Path · Name
└── Rules (not asked)
Accepted ── Problem
Findings
├── Finding
└── Rules ── Rule ── Module
Project
├── Spec ── Location ── Address | Path
├── Languages ── Language ── Module ── Location · Lock · Cache
├── code graph (below)
└── Files (untracked)
Obstacles ── Obstacle ── Path
Lock ── Digest · Address
Catalog ── Version · Entries ── Entry ── Kind · Description · Example · Address · Digest
Repository ── File
```

## 3. The order

| layer | concepts | uses |
|---|---|---|
| 0 | Digest, Address, Path, Location, Name, Version, Subject, Description, Example, Trust, Origin, Problem, Finding | nothing |
| 1 | `repository`: Repository, File · `files`: Files · `catalog`: Catalog, Entries, Entry, Kind | 0, the disk, Git, the definitions below |
| 2 | `spec`: Spec | 0, the reader below |
| 3 | `lock`: Lock | 0 |
| 4 | Module | 0, 1, 3, the Cache |
| 5 | `language`: Language, Languages · `rule`: Rule, Rules | 0, 4, the definitions and modules below |
| 6 | `project`: Project, Obstacle, Obstacles | 0, 1, 2, 5, the graph below |
| 7 | Findings | 0, 5 |
| 8 | `accepted`: Accepted, Judgment | 0, 5, 7 |
| 9 | the processes | all below |

No circle: each layer uses only those below it. Where two seemed to need each other, a third was taken out:

- Spec and Lock: `take` digests the spec's text into a lock; neither knows the other.
- Lock and Module: a module is checked against the lock; taking a lock fetches through the `Cache`, never a
  `Module`.
- Catalog and Spec: an entry gives its `line()` as text; the spec takes lines. `add` brings the two together.
- Spec and Languages, Rules: the spec gives locations; `Languages::load` and `Rules::load` take locations, not a
  spec.
- Rules and Project: rules do not run themselves over a project; `check` asks `run` below, and makes `Findings` of
  what comes back. So the rule layer is below the project, and `Findings` above both.
- Accepted and Judgment: `judge` makes a `Judgment`; a `Judgment` holds findings and problems, not what was
  accepted.

Modules of their own: `repository`, `files`, `catalog`, `spec`, `lock`, `language`, `rule`, `project`, `accepted`.
The values of layer 0 each have a file of their own at the crate's root, as do `Module` and `Findings`; `problem`
holds `Origin`, `Problem` and `Finding` together. The processes are files named for their action. The text form of
`arch/arch.lock` is in `lock`, that of `arch/arch.accepted` in `accepted`.

## 4. The main flows

```
Repository::find(here):
  for directory from here up to worktree.top(here), up to the disk's top where Git has none:
    Repository(directory).spec().exists() → Here(Repository(directory))
    (directory / arch.spec) exists        → Outdated(directory)  -- "arch.spec is in arch/ since 0.1.4: `linter upgrade` moves it"
  Nowhere(here)                             -- "no arch/arch.spec in <here> or above: `linter init` writes one"

upgrade(here):
  Repository::find(here) is not Outdated(directory) → NothingMoved
  target = Repository(directory)
  moves = arch.spec → target.spec(), arch.lock → target.lock(), arch.view → target.accepted(), those whose source is there
  a target that exists → refused, naming it; nothing moved
  move each, byte for byte, making arch/
  Moved(moves)

begin(here, catalog, cache):
  repository = Repository(here)
  repository.spec().exists() → "there is an arch/arch.spec already"
  entries = catalog.entries()                                   -- a catalog that is no release says why
  languages = entries.find_by_endings(Files(here).paths())       -- none → "no file here is in a language of <catalog.version()>"
  rules = entries.get_by_name("cycles"), entries.get_by_name("versions")  -- Unknown → "`<name>` is not in <catalog.version()>"
  text = the line() of each language, then of each rule, `cycles "files"`, `versions`,
         a comment that layers come next, after `linter add uses`,
         a comment that what is wrong today may be accepted with `linter accept`, as a person decides
  lock = take(Spec::lenient(text), none, catalog, cache)         -- Unfetched → nothing written, not even arch/
  repository.spec().write(text); repository.lock().write(lock.text())

take(spec, previous or none, catalog, cache):
  for address in spec.addresses():
    digest = previous.digest(address)                 -- when there is a previous lock and it locks the address
          else catalog.digest(address)                -- when the release was built with one
          else Digest::of(cache.fetch(address))       -- Unfetched(address, why)
  Lock(Digest::of(spec.text()), digests)

lock(repository, catalog, cache):
  spec = Spec::lenient(repository.spec().read())
  previous = Lock::parse(repository.lock().read())     -- Absent → none
  repository.lock().write(take(spec, previous, catalog, cache).text())

read(repository, spec, lock or none, cache):
  lock is none                  → "there is no arch.lock: run `linter lock`"
  lock.covers(spec.text()) is Stale → "arch.spec changed since it was locked: run `linter lock` if it is meant"
  languages = Languages::load(spec.languages(), lock, cache, repository)
  files = Files(repository.root()).without(each path where spec.ignores(path))
  obstacles = Obstacles(
      Inner(entry) for each entry of files.inner(),
      Installed(directory, files.count_inside(directory)) for each directory of files.directories()
        where languages.any_marks(directory), the directories inside it passed over)
  obstacles not empty → Stopped(obstacles)
  Project(repository.root(), spec, graph(files.paths(), spec.is_test, languages), files.untracked())

check(repository, trust, cache):
  spec = Spec::strict(repository.spec().read())        -- "arch.spec:7: no `rule "uses" "<url>"` is declared: linter add uses"
  lock = Lock::parse(repository.lock().read())         -- Absent → none
  project = read(repository, spec, lock, cache)
  rules = Rules::load(spec.rules(), lock, cache, repository)
  asked, not_asked = rules.split(trust)
  project, Findings::of(run(asked, project), not_asked)

judge(repository, trust, cache):
  project, findings = check(repository, trust, cache)
  judgment = Accepted::parse(repository.accepted().read()).judge(findings)
  spec = project.spec()
  spec.formatted() ≠ spec.text() → judgment.add(Problem(Spec, arch/arch.spec,
                                     "is not written as `linter fmt` writes it", hint "`linter fmt` writes it so"))
  project, judgment

accepted.judge(findings):
  left = the counts
  each finding of findings.list(): left[finding.problem()] > 0 → known, one less left; else new
  gone = each problem with some left whose origin findings.was_asked(origin):
         Problem(Accepted, arch/arch.accepted, "knows a problem that is gone: <path>: <once | twice | n times>",
                 hint "`linter forget` drops it")
  Judgment(known, new, gone, findings.not_asked())

accept(repository, trust, cache):
  _, findings = check(repository, trust, cache)
  previous = Accepted::parse(repository.accepted().read())
  repository.accepted().write(previous.accept(findings).text())
    -- each problem found whose origin is acceptable(), as often as it was found;
    -- and, whole, those of previous whose rule findings did not ask

forget(repository, trust, cache):
  _, findings = check(repository, trust, cache)
  previous = Accepted::parse(repository.accepted().read())
  repository.accepted().write(previous.forget(findings).text())
    -- of each problem, as many as were accepted and are still found;
    -- and, whole, those whose rule findings did not ask

add(names, repository, catalog, cache):
  spec = Spec::lenient(repository.spec().read())
  lock = Lock::parse(repository.lock().read())         -- Absent → none
  entries = each name: catalog.entries().get_by_name(name)   -- Unknown → "`<name>` is not in <catalog.version()>"
  languages = Languages::load(spec.languages(), lock, cache, repository)
  for entry in entries:
    there = languages.get_by_name(entry.name()).location()   -- a language entry
            spec.rule(entry.name())                          -- a rule entry
    there is not none and ≠ entry.address() → refused: "arch.spec has `<name>` already: <there>"; nothing written
  missing = entries whose there is none
  text = spec.with_lines(the line() of each of missing)
  missing not empty → repository.spec().write(text)
  written = Spec::lenient(text)
  tell, of each entry, added or there already; written.find_undeclared_checks(); written.find_unused_rules()

readdress(from → to, repository):
  text = Spec::lenient(repository.spec().read()).readdressed(from → to)
  Spec::lenient(text) does not read → its error; nothing written
  repository.spec().write(text)

format(repository):
  spec = Spec::lenient(repository.spec().read())
  spec.formatted() ≠ spec.text() → repository.spec().write(spec.formatted()); Changed
  else Unchanged

describe(name, found, cache):
  found is Nowhere → Nothing
  repository = found's; spec = Spec::lenient(repository.spec().read())
  lock = Lock::parse(repository.lock().read())         -- Absent → none
  spec.rule(name) is a location → Rule::of(name, location, Module::load(location, lock, cache, repository)).description()
  else Languages::load(spec.languages(), lock, cache, repository).get_by_name(name).description()
  else Nothing

place(path, repository, cache):
  spec = Spec::lenient(repository.spec().read())
  lock = Lock::parse(repository.lock().read())         -- Absent → none
  language = Languages::load(spec.languages(), lock, cache, repository).first_reading(path)
  language is none → No
  language.joins_directory(path)

architects(found, cache):
  found is Nowhere → no architects, no rule running programs, 0 accepted
  repository = found's; spec = Spec::lenient(repository.spec().read())
  lock = Lock::parse(repository.lock().read())         -- Absent → none
  spec.find_architects(),
  Rules::load(spec.rules(), lock, cache, repository).find_running_programs(),
  Accepted::parse(repository.accepted().read()).count()
```

Asked of the catalog, who asks goes to it directly: `catalog.version()`, `catalog.entries().get_by_name(name)`, and
of the entry `line()` and `summary()`.

## 5. Where the cases differ

- **Entry kinds**: `Rule(Subject)`, its subject one of architecture, code, files, tool; or `Language(Definition)`,
  its subject language. All have a name, description, example, address and perhaps a digest. They differ in
  `line()` (`rule "<name>" "<address>"`, `language "<address>"`), in what `find_by_endings` reads, and in where
  `add` looks for the name in the spec. A new kind gives its own line; `Entries` and the processes do not change.
- **Locations**: `Address` or `Path`. Both give a `Module`. An address is locked, kept in the cache, fetched when
  missing and checked against its digest; a path is read from the repository and never locked.
- **Origins**: all make a `Problem`; only `Rule` is `acceptable()`; `Rule` and `Allowance` are of a rule, and are
  dropped with it when it is not asked. A new origin says for itself whether it may be accepted and which rule it
  is of; `Accepted` and `Findings` ask, and change not.
- **Obstacles**: `Inner` and `Installed` both stop the reading and say their mending; `Installed` counts its files.
  A new one is a new kind with its own message; `read` collects them all the same.
- **Where the repository is**: `Here`, `Outdated`, `Nowhere`, each with its own message. `describe` and the
  architects take `Nowhere` as no spec; everyone else is told it. `Outdated` is refused to everyone.
- **Catalogs**: `Release`, `ByHand`, `NoCatalog`, `BadDefinition`. Only a release answers; the others say why
  not, and know no digest.

## Decided

- The cache fetches as well as keeps. This package never opens the network itself.
- Walking up, the first directory that has `arch/arch.spec` or `arch.spec` decides which of the two it is;
  `arch/arch.spec` is looked for first. `upgrade` moves exactly what that walk refused: when the walk finds
  `arch/arch.spec` first, or nothing, nothing moves.
- `upgrade` moves the files byte for byte, and refuses, before moving any, when a file it would move to is there.
  `arch.accepted`'s reader passes over the old `layers` block.
- `begin` writes in the directory where who asks is, from the files Git lists below it, whatever is above it; it
  writes the spec and the lock together, once the lock is taken.
- A lock is taken from the spec read leniently: locking is part of writing the spec.
- The catalog is read whole: one language definition that does not read makes it `BadDefinition`. That its version
  is the program's own is checked when the program is built, not when it runs.
- The release's digest is known to a lock only from a `Release`. A program built by hand fetches what it locks.
- A module whose bytes do not have its locked digest is `Altered(address)`.
- An installed mark is looked for on disk, so a mark Git ignores counts. A marked directory counts the files Git
  lists in it that the spec does not ignore; one with none is no obstacle. Both kinds of obstacle are told in one
  answer, inner repositories first.
- A spec's ignoring of a directory, `inner/`, is answered by the reader below, as of a file.
- `run` is given only the rules asked, and `Findings` keeps nothing of or about a rule not asked.
- `arch/arch.accepted` begins with a comment, then a `problems` block with one line each time a problem was found,
  sorted by rule, path and message: a problem found twice is two equal lines. A line is three quoted texts: the
  rule, the path, the message; none may be empty. In them `"` is `\"`, `\` is `\\`, a line break `\n`, a tab `\t`,
  any other control character `\u{hex}`.
- Accepting and forgetting keep whole what was accepted of a rule not asked: nobody knows it then.
- The spec's own problem when it is not formatted says ``is not written as `linter fmt` writes it``, with the hint
  `` `linter fmt` writes it so ``.
- A rule or language of the catalog is in the spec already when the spec has its name at the same address; at
  another, adding is refused for rules as for languages, and nothing is written.
- An entry not in the catalog is `` `<name>` is not in <version> ``, for `add` as for `begin`.
- `describe` answers of the spec only, and is `Nothing` where the spec names neither; who asks turns to the catalog
  then. `place` is `No` where no language of the spec reads the file.
- `count()` counts each accepted problem as often as it was accepted.
