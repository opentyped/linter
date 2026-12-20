# The concepts of `arch`

A repository as the linter holds it: its spec, the lock of that spec, what was accepted, the project read for it,
and what a check finds. Designed from `requirements.md` alone, then written; this says the code as it is, and where
it departs from the first design, what it does and why.

## 1. The concepts

Given from outside, and not designed here: the disk; Git, through `source` (`Root::find` walks up to the top of
the repository a directory is in, `Repository::files` lists the files below one, and which are untracked); the
`Cache` (`download::Cache`), which keeps bytes by SHA-256, and a module's `Pin`, which loads it and fetches an address
that is not kept: this package never opens the network itself; and the packages below:

- `spec`: the spec as read (`Spec`), and finished (`Spec::finished`, where a check that names an undeclared rule is
  an error at its line), its `format`, `add` of a line, a KDL string `Literal`; `DigestMap`, `Name`, `Path`,
  `layer::File` (a file as layers see it), `Address` (where a language is); `Lock`, and `Stored`, a file
  kept in `arch/` that reads from its text and writes as it.
- `lang`: a language's `Definition`. `hash`: `Sha256`, what bytes are, which a lock and a catalog hold as it
  is. `wasm`: `PinMap`, what a lock pins, whose `Pin` loads the bytes of a location, and the one `runtime`.
  `source`: `Languages`, `Code`, `Selection`, `Installation`. `host`: `Repository`, which is the project;
  `Finding`, `Report`, `Trust`, `ModuleMap` (the rules loaded), `lint`, which runs them, and `describe`, what a
  rule's module says of itself. `graph`.

Who uses this package takes these from their own packages: it shows only what is its own.

The design's values `Digest` (a `hash::Sha256`), `Address`, `Path`, `Location`, `Name`, `Trust` and `Finding` are
those of the packages below. Where a module is, as the spec writes it, is a `spec::Address` (`Address::as_str`,
`Module::address`): a location; one that parses as a `download::Address` is a URL, and only it is locked.

### Values

- **Subject** (`catalog::Subject`): what a rule is about: architecture, code, files, tool. A language is no rule of
  a subject: it is the other `Kind`, and `language` is the word its kind is shown by. Its path tells it from what an
  architect judges, `team::Subject`.
- **Example** (`catalog::Example`): a spec and what it finds, as an entry of the catalog shows it.
- **Problem** (`accepted::Problem`): a finding without its line: its rule, its path, its message. A problem that
  moved is the same problem. It reads from its line of `arch/arch.accepted` (`TryFrom<&KdlNode>`), a line that says
  no more than it, and writes as it (`Display`): the rule, the path and the message, each a `Literal`. Nobody
  but `Accepted` asks for it.
- **NoLock**: that there is no lock of a spec's very text, and why: `Missing`, there is no lock; `Changed`, the
  lock is of another text. It is what `Arch::locked` answers, and lives beside `Arch`, in `arch.rs`. It shows as
  what who asks is told (``there is no arch.lock: run `linter lock` ``, ``arch.spec changed since it was locked:
  run `linter lock` if it is meant``), and is an error where it stops a check.
- The origin of a finding is its rule's name, or `parse`, `spec`, `allow` (a comment that lets a rule off without
  saying why) or `accepted`: `host` writes it so. Only a rule's may be accepted, and that is said once, where
  `Accepted` is collected; `accepted` is not among those left out, as no finding of it is ever collected.

### Entities

- **Arch**: what is kept of a repository in `arch/`: the text of its spec, the files beside it, and where the
  repository is (`root`, a `source::Root`); with the cache of what its spec names. It is the design's `Repository`
  with its three `File`s: the spec's text is held, `read::<T>()` and `save(&T)` read and write the files kept beside
  it (`Lock`, `Accepted`), each a `Stored`, and writing makes `arch/` when it is not there. A file that is not there
  is none; one that cannot be read is an error naming it. Asked: `find(here)`, the nearest above with
  `arch/arch.spec`, none, or the error of one of 0.1.3; `open(here)`, the same where there must be one;
  `init(here, catalog, cache)`, a new one, where none is here or above; `text()`; `locked()`, the lock of this very
  text, or why there is none (`NoLock`), and an error only when the lock cannot be read; `pin(known)`, the lock of the
  spec as it is, which `save` keeps; `rewrite(text)`, whether the spec was another; `add(entries)`, the entries it
  added; `replace(addresses)`. `module(pins, location)` is the bytes of what the spec names, as the `PinMap` that
  `pins(digests)` makes of a lock's digests pins it. The spec is read from `text()` by who needs it, finished
  (`Spec::finished`) or not.
- **Linter** (`arch::Linter`, in `linter.rs`): the linter of one repository, with its spec and modules in hand: the
  spec of an `Arch`, read strictly, with the modules it names as a lock pins them, and the runtime they run in. It is
  what checking takes, and describing and placing a file; the app of the same name means the same.
  `Linter::locked(&arch)` takes the lock of the spec's very text, and refuses as `NoLock` says;
  `Linter::last_locked(&arch)` takes the last lock as it is, or none. Asked: `repository()`, the project read for a
  check; `lint(trust)`; `check(trust)`; `describe(name)`; `file(path)`. Its `definitions()`, the walk over the
  spec's languages each with its definition, read only when it is come to, is its own.
- **Catalog** (`catalog::Catalog`, its one address, beside its entries): the release built into the program: its version
  and its entries. `Catalog::own()` is the release, or none when the program was built by hand; a text that does not
  read is an error, `is no catalog`, and of a language's definition that does not read, the error names it. `released()`
  is the same where there must be one, else `this program was built by hand, …`. Asked: `get(name)`, the entry of that
  exact name, or the error ``no rule or language is called `<name>` ``; `digests()`, what the release was built with, by
  URL. A release's `catalog.json` is the catalog itself: it reads from it (`FromStr`) as it derives `Deserialize`, each
  entry through its record, and says `is no catalog` where it reads.
- **Entry** (`catalog::Entry`): a rule or language of the catalog: its name, its `Kind`, its URL, and its SHA-256 when
  who built the program built the release too. It is read from a `Record`, the entry as the catalog's JSON writes it,
  private in `catalog/entry.rs` beside it, as `Problem` is in `accepted.rs` (`#[serde(try_from = "Record")]`): a record
  and an entry are one item of a catalog, and only the entry reads its record. Serde keeps only the message of an error,
  so a definition that does not read is named with its reason in it. Asked: `about()`, `example()`, `summary()` (the
  first sentence, after `` `<name>`: `` where it begins so, line breaks as spaces, the period dropped), `module()` (the
  line that names it in a spec).
- **Kind** (`catalog::Kind`): `Rule { subject, about, example }` or `Language(Definition)`. Shown as its subject.
- **Accepted**: what was accepted, each problem as often as it was found, kept in `arch/arch.accepted`. Asked:
  `len()`; `settle(report)`, which moves each finding that takes an accepted problem to those known, but a firm one,
  which stays, beside a finding that the problem it takes lets off what nothing lets off; and adds one for each
  accepted problem left whose rule was asked. Collected (`FromIterator`) from findings: each a rule found that is
  not firm, as often as it was found. Its text begins with a comment, then a `problems` block, a `Problem`'s line each; a
  `layers` block, of 0.1.3, is passed over whole, and any other block is an error.

### Collections, maps and indexes

- The catalog's entries are a list, in its order. The files Git lists are `source::Files`. The digests of a lock
  are a `spec::DigestMap`. The addresses `replace` is given are a `BTreeMap` of each address to the next.
- The design's `Languages` is `Linter::definitions()`, without a type: reading the code collects it, `file` takes
  the first that reads a path, `describe` the one of a name. `Arch::add`, which reads its new text leniently, reads
  the `definition` of each other language itself.
- The design's `Rules` are `host::ModuleMap`, and its `split(trust)` is done by `host::lint`, which lists the rules
  not asked in the report.
- The design's `Obstacles` are the two refusals of `Linter::repository`, each a message with its mending: a type for
  them would be asked by nobody but the one function that tells them.
- The design's `Findings` and `Judgment` are one `host::Report`: what is found, what was known, what is let off,
  and the rules not asked.

### Relations

A file belongs to the first language of the spec whose endings it has. A finding has one problem; an accepted
problem is taken by at most as many findings as it counts. An entry has one kind. A linter is of one arch.

| concept | needs |
|---|---|
| Subject, Example | nothing |
| Problem | a finding, a KDL line and `Literal` below |
| Entry, Kind | Subject, Example, their Record, a Definition, a Sha256 and the line of a module below |
| Catalog | Entry, a DigestMap below |
| Accepted | Problem, findings and reports below |
| Arch, NoLock | Catalog, Entry, upgrade's OLD_SPEC, the cache, Git, the disk, the spec below |
| Linter | Arch, Accepted, PinMap, the runtime, the spec, the host below |

### Processes

`upgrade` is a function of its own file: it works where there is no `Arch` yet. Beginning (`Arch::init`), locking
(`Arch::pin`, kept by `save`), adding (`Arch::add`) and replacing addresses (`Arch::replace`) write the files of
`arch/`, and are `Arch`'s; reading the project (`Linter::repository`), linting and checking are `Linter`'s. Formatting
is `arch.rewrite(spec::format(arch.text())?)`, written where `linter fmt` is. None is a fixpoint: finding the
repository walks up a finite chain of directories.

## 2. How the smaller make the larger

```
Arch ── the spec's text · Root · Cache
└── Lock, Accepted (Stored, beside it in arch/)
Linter ── &Arch · Spec · PinMap · runtime
└── repository ── definitions ── Arch::module
Accepted ── Problem
Catalog ── Entry ── Kind ── Subject · Example | Definition
           └─ Record (its form in a release, private)
```

## 3. The order

| layer | files | uses |
|---|---|---|
| 0 | `catalog/subject`, `catalog/example` | the packages below |
| 1 | `catalog/entry` | 0 |
| 2 | `catalog`, `accepted` | 0, 1 |
| 3 | `upgrade` | 2 |
| 4 | `arch` | 1, 2, 3 |
| 5 | `linter` | 2, 4 |

No circle: each uses only those of the layers before it. Where two seemed to need each other, a third was taken out:

- Catalog and Entry: an entry's form in a release, its `Record`, is read into an entry in `entry.rs`; an entry knows
  nothing of the catalog. The parts of the catalog take each other from their own files (`example`, `subject`), and
  not through what `catalog.rs` shows.
- Arch and Linter: a linter borrows its arch and is made from it (`Linter::locked(&arch)`); Arch knows nothing
  of Linter. What both need, the bytes of a module the spec names, is `Arch::module(pins, location)`, with
  `pins(digests)` and `definition(bytes, location)` beside it.
- Accepted and Problem: the finding of a problem that is gone is made where they are counted.
- Spec and Lock: `Arch::pin` digests the spec's text into a lock; neither knows the other.

## 4. The main flows

```
Arch::find(here):
  the nearest directory up to the top of Git, or the disk's, with arch/arch.spec → Some(Arch(its text))
  else the nearest with arch.spec → "arch.spec is in arch/ since 0.1.4: `linter upgrade` moves it"
  else None                     -- open: "no arch/arch.spec in <here> or above: `linter init` writes one"

upgrade(here):
  the nearest directory with arch.spec and no arch/arch.spec, or false
    -- one called `arch` below the top of Git is the arch/ of a root, and passed over: its arch.spec is of 0.1.4
  arch.spec, arch.lock, arch.view → arch/arch.spec, arch/arch.lock, arch/arch.accepted, those that are there; true

Arch::init(here, catalog, cache):
  arch/arch.spec here → "there is an arch/arch.spec already"
  arch/arch.spec above, up to the top of Git → "there is an arch/arch.spec above, in <root>"
  the line of each language of the catalog that reads a file Git lists here  -- none → "no file here is in a language of <version>"
  the lines of `cycles` and `versions`, and their checks (RULES)    -- one not there → "no rule or language is called `<name>`"
  the comments of what comes next (STEPS): layers after `linter add uses`, and `linter accept`, as a person decides
  pin it with catalog.digests()    -- one that cannot be had: nothing is written, not even arch/
  write the spec, then save the lock     -- a spec that cannot be written leaves no lock

arch.pin(known):
  for each URL the spec (strict) names: known's digest, else the SHA-256 of what it answers now
  Lock(SHA-256 of the text, those)
  -- `linter lock`: save(pin(the last lock's, then the release's)); `--update`: save(pin(none))

arch.locked():
  arch.lock there and unreadable → the error, naming it
  no lock → NoLock::Missing        -- "there is no arch.lock: run `linter lock`"
  its spec's digest is not the text's → NoLock::Changed   -- "arch.spec changed since it was locked: …"
  -- `linter add` relocks only what is locked, and stops at a lock it cannot read

Linter::locked(arch):        arch.locked()?? ; spec (strict) ; modules as that lock pins them
Linter::last_locked(arch):   spec (strict) ; modules as the last lock pins them, or none

linter.repository():
  the first repository inside that the spec does not ignore → "<inner>/ is a Git repository of its own, …"
  the spec's languages, each read
  the outermost directories a language marks installed, among what is not ignored → "this is installed or built,
    …:\n  node_modules: 2 files …" (one is "1 file"), at most ten, then "and N more", and the mending once
  the project: its root, its spec, the graph of its code (ignored not read, tests as tests), its untracked files

linter.lint(trust):
  host::lint(repository, the rules loaded from modules, trust)   -- those that run programs, untrusted, not asked

linter.check(trust):
  report = linter.lint(trust)
  accepted.settle(report)  -- each finding takes a problem accepted, if one is left: known; else new;
                           -- a firm one stays new, and the problem it took: "accepts a problem nothing lets off: …"
                           -- one accepted and left, whose rule was asked: "knows a problem that is gone: <path>: <message>"
  spec::format(text) ≠ text → a finding of arch/arch.spec: "is not written as `linter fmt` writes it"

accept:  save(Linter::locked(arch).lint(Programs).all().collect::<Accepted>())   -- the firm left out
forget:  save(Linter::locked(arch).check(Programs).accepted.iter().collect::<Accepted>())

arch.add(entries):
  modules as last locked
  text = the spec's, with spec::add of each entry's line; the entries it was not named with yet
  a language entry whose name a language of the new spec (lenient) has at another location
    → "arch.spec has `<name>` already: <there>"
  arch.rewrite(text)
  -- `linter add` relocks when it was locked before, and tells the checks that name an undeclared rule and the
  -- rules it added that no check uses, as `spec::Spec` answers them

arch.replace(addresses):
  each quoted address becomes the quoted one it is mapped to; the text must read (lenient); arch.rewrite

linter.describe(name):   -- Linter::last_locked
  a rule of that name → what its module says of itself
  else a language of that name → what its definition says
  else none

linter.file(path):       -- Linter::last_locked
  the first language that reads path: File::Stem when it joins a file with its directory, else File::Plain
  none → File::Plain
```

## 5. Where the cases differ

- **Kinds of entry**: `Rule` and `Language` differ in their line (`rule "<name>" "<url>"`, `language "<url>"`),
  in what they say of themselves, in having an example, and in which reads files for `init`.
- **Locations**: a URL is locked, kept in the cache, downloaded when missing and checked against its digest; a
  path is read from the repository and never locked.
- **Origins**: a rule's finding may be accepted; what does not parse, the spec's own, and an allowance without a
  reason may not; what was accepted and is gone is never collected.
- **Where the repository is**: here, nowhere (`describe` and the architects go on without), or where 0.1.3 left
  it, which is refused to all but `upgrade`.
- **How a spec stands to its lock**: locked to its very text, which checking needs; locked before it changed, or
  not at all (`NoLock`), which describing, placing and adding go on with, as the last lock has it; or a lock that
  cannot be read, which is an error to all.
- **Catalogs**: a release answers; one built by hand is none; one that does not read is an error.

## Decided

- The cache downloads as well as keeps. This package never opens the network itself.
- `find` looks for `arch/arch.spec` first, and only then for `arch.spec`; `upgrade` moves the nearest whose
  `arch.spec` is not beside an `arch/arch.spec`, byte for byte, making `arch/`. A directory called `arch` below the
  top of Git is the `arch/` of the root above it, which `find` finds there: `upgrade` passes it over, from wherever it
  is asked. The top itself may be called `arch` and be of 0.1.3: the walk does not go above it.
- A lock is taken from the spec read strictly, as checking reads it: a spec that names an undeclared rule is not
  locked. Writing it (`add`, `replace`) reads it leniently, and formatting needs KDL only.
- `init` takes the digests of the release alone: a new spec has no lock before it. It looks for a spec as far up as
  `find` does, and refuses one here or above; it asks whether an `arch/arch.spec` is there at all, as it always
  asked of its own directory, where `find` asks for a file. What the spec names is had before anything is written;
  the spec is written, and then its lock.
- `describe` and `file` read the spec strictly, and the modules as last locked, or none: `Linter::last_locked`.
  Nothing but who asks keeps such a linter from checking; every check is made from `Linter::locked`.
- A check reads the lock once, before the spec, and refuses one that is not of the spec's very text.
- `Arch::locked` answers a missing lock and a changed spec as `NoLock`, and only a lock that cannot be read as an
  error: `linter add` is told the three apart.
- An inner repository stops reading before the languages are read, and only the first is told; installed code is
  told after, the outermost of each, with how many files Git lists in it that the spec does not ignore.
- `run` is given only the rules asked, and a report says which were not; what was accepted of a rule not asked is
  never gone.
- `arch/arch.accepted`: a line is three quoted texts, the rule, the path, the message, each a `Literal`, and no
  more: another value, a property or lines below it are refused, showing the line. An empty text reads as it is
  written: the requirements refuse a line without a path or a message, and leave an empty one open, so the code
  kept its answer. Sorted, a problem found twice is two equal lines. Its block is matched once: `problems` is read,
  `layers` passed over whole, any other refused, with lines or without.
- The spec's own problem when it is not formatted says ``is not written as `linter fmt` writes it``, hinted
  `linter fmt`.
- A language of the catalog whose name the spec has at another location is refused, and nothing is written. A
  rule of a name the spec has is refused by `spec::add`'s reading of the new text, as any line that does not read.
- An entry not in the catalog is told by `Catalog::get`: ``no rule or language is called `<name>` ``, to `linter
  add` and to `init` alike; `linter describe`, which may find none, does not take it as an error.
- The catalog is in `arch`, as `arch::catalog`, by the user's word, though no repository keeps it: it is what a spec
  begins with and grows by. `Catalog` has that one path, and is not shown at the crate's top as well.
- `Linter` is in `arch`, in `linter.rs`. A linter uses an arch and is no part of it, so it may belong above this
  package, with what runs the whole lint; that is a question for the next design, and no rename answers it.
