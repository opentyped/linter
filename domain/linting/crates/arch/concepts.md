# The concepts of `arch`

A repository as the linter holds it: its spec, the lock of that spec, what was accepted, the project read for it,
and what a check finds. Designed from `requirements.md` alone, then written; this says the code as it is, and where
it departs from the first design, what it does and why.

## 1. The concepts

Given from outside, and not designed here: the disk; Git, through `source` (`Folder::find` walks up to the top of
the repository a directory is in, `Files::of` lists the files below one, and which are untracked); the `Cache`
(`source::Cache`), which keeps bytes by SHA-256 and downloads a URL when asked: this package never opens the network
itself; and the packages below:

- `spec`: the spec read strictly (`Spec`, where a check that names an undeclared rule is an error at its line) or
  leniently (`Draft`), its `format`, `add` of a line, `Quoted` text; `Digest`, `DigestMap`, `Location`, `Name`,
  `Path`, `File` (a file as layers see it); `Lock`, and `Stored`, a file kept in `arch/` that reads from its text
  and writes as it.
- `lang`: a language's `Definition`. `source`: `Modules`, the bytes of a location as a lock pins it; `Languages`,
  `Code`, `Installed`. `host`: `Repository`, which is the project; `Finding`, `Report`, `Trust`, `ModuleMap` (the
  rules loaded), `lint`, which runs them, and `describe`, what a rule's module says of itself. `graph`.

The design's values `Digest`, `Address`, `Path`, `Location`, `Name`, `Trust` and `Finding` are those of the packages
below. An address is a `Location` that `source::is_remote` says is one; only it is locked.

### Values

- **Subject**: what a rule is about: architecture, code, files, tool. A language is no rule of a subject: it is
  the other `Kind`, and `language` is the word its kind is shown by.
- **Example**: a spec and what it finds, as an entry of the catalog shows it.
- **Problem**: a finding without its line: its rule, its path, its message. A problem that moved is the same
  problem. It is the crate's own: `Accepted` counts them, and nobody else asks.
- The origin of a finding is its rule's name, or `parse`, `spec`, `allow` (a comment that lets a rule off without
  saying why) or `accepted`: `host` writes it so. Only a rule's may be accepted, and that is said once, where
  `Accepted` is collected.

### Entities

- **Arch**: the repository: where it is (`folder`), the text of its spec, and the cache of what its spec names. It
  is the design's `Repository` with its three `File`s: the spec's text is held, `read::<T>()` and `save(&T)` read
  and write the files kept beside it (`Lock`, `Accepted`), each a `Stored`, and `write` makes `arch/` when it is not
  there. A file that is not there is none; one that cannot be read is an error naming it. Asked: `find(here)`, which
  is the nearest above with `arch/arch.spec`, none, or the error of one of 0.1.3 (`Here | Nowhere | Outdated`);
  `open(here)`, the same where there must be one; `text()`; `spec()` (strict); `locked()`, the lock when it is of
  this very text; `rewrite(text)`, whether the spec was another; `project()`; `lint(trust)`; `check(trust)`.
  `modules(lock)` is where what the spec names is had, as a lock pins it, or none.
- **Catalog**: the release built into the program: its version and its entries. `Catalog::own()` is the release,
  or none when the program was built by hand; a text that does not read is an error, `is no catalog`, and a
  language's definition that does not read one naming it. `released()` is the same where there must be one, else
  `this program was built by hand, …`. Asked: `get(name)`, the entry of that exact name or none, each caller
  saying in its own words why it needs one; `digests()`, what the release was built with, by URL. It reads from
  its JSON (`FromStr`) through `Listing` and `Listed`, the form a release writes.
- **Entry**: a rule or language of the catalog: its name, its `Kind`, its URL, and its SHA-256 when who built the
  program built the release too. Asked: `about()`, `example()`, `summary()` (the first sentence, after its name,
  line breaks as spaces, the period dropped), `module()` (the line that names it in a spec).
- **Kind**: `Rule { subject, about, example }` or `Language(Definition)`. Shown as its subject.
- **Accepted**: what was accepted, each problem as often as it was found, kept in `arch/arch.accepted`. Asked:
  `len()`, `know(report)`. Collected (`FromIterator`) from findings: each a rule found, as often as it was found.
  Its text begins with a comment, then a `problems` block, one line each; a `layers` block, of 0.1.3, is passed
  over.

### Collections, maps and indexes

- The catalog's entries are a list, in its order. The files Git lists are `source::Files`. The digests of a lock
  are a `spec::DigestMap`.
- **definitions**: the walk over the languages of a spec, each location with its definition, read from `Modules`
  only when it is come to. It is the design's `Languages`, without a type: reading the code collects it, `place`
  takes the first that reads a path, `describe` the one of a name, `add` looks for a name at another location.
- The design's `Rules` are `host::ModuleMap`, and its `split(trust)` is done by `host::lint`, which lists the rules
  not asked in the report.
- The design's `Obstacles` are the two refusals of `read`, each a message with its mending: a type for them would
  be asked by nobody but the one function that tells them.
- The design's `Findings` and `Judgment` are one `host::Report`: what is found, what was known, what is let off,
  and the rules not asked.

### Relations

A file belongs to the first language of the spec whose endings it has. A finding has one problem; an accepted
problem is taken by at most as many findings as it counts. An entry has one kind.

| concept | needs |
|---|---|
| Subject, Example | nothing |
| Problem | a finding below |
| Entry, Kind | Subject, Example, a Definition, a Digest and the line of a module below |
| Catalog | Entry, Kind, a DigestMap below |
| Accepted | Problem, findings and reports below |
| definitions | Modules, the spec's languages below |
| Arch | Accepted, read, the cache, Git, the disk, the spec below |

### Processes

Each is a function of its own file, but `read`, which `Arch::project` and `Arch::lint` ask, and `lint` and `check`,
methods of `Arch`: `upgrade`, `init`, `lock`, `add`, `readdress`, `place`, `describe`. Formatting is
`arch.rewrite(spec::format(arch.text())?)`, written where `linter fmt` is. None is a fixpoint: finding the
repository walks up a finite chain of directories.

## 2. How the smaller make the larger

```
Arch ── the spec's text · Folder · Cache
├── Lock, Accepted (Stored, beside it in arch/)
└── project ── read ── definitions ── Modules
Accepted ── Problem
Catalog ── Entry ── Kind ── Subject · Example | Definition
```

## 3. The order

| layer | files | uses |
|---|---|---|
| 0 | `entry` (Entry, Kind, Subject, Example), `problem`, `definitions` | the packages below |
| 1 | `catalog`, `accepted` | 0 |
| 2 | `upgrade`, `read` | 0, 1 |
| 3 | `arch` | 1, 2 |
| 4 | `lock`, `add`, `readdress`, `place`, `describe` | 0, 1, 3 |
| 5 | `init` | 0, 1, 3, 4 |

No circle: each uses only those of the layers before it. Where two seemed to need each other, a third was taken out:

- Catalog and Entry: a release's form, `Listed`, is read into an entry by the catalog; an entry knows nothing of
  the catalog.
- Arch and read: `read` takes the spec and the modules, not an `Arch`.
- Accepted and Problem: the finding of a problem that is gone is made where they are counted.
- Spec and Lock: `lock` digests the spec's text into a lock; neither knows the other.

## 4. The main flows

```
Arch::find(here):
  the nearest directory up to the top of Git, or the disk's, with arch/arch.spec → Some(Arch(its text))
  else the nearest with arch.spec → "arch.spec is in arch/ since 0.1.4: `linter upgrade` moves it"
  else None                     -- open: "no arch/arch.spec in <here> or above: `linter init` writes one"

upgrade(here):
  the nearest directory with arch.spec and no arch/arch.spec, or false
  arch.spec, arch.lock, arch.view → arch/arch.spec, arch/arch.lock, arch/arch.accepted, those that are there; true

init(here, catalog, cache):
  arch/arch.spec there → "there is an arch/arch.spec already"
  the line of each language of the catalog that reads a file Git lists here  -- none → "no file here is in a language of <version>"
  the lines of `cycles` and `versions`, and their checks                     -- one not there → "there is no `<name>`"
  the comments of what comes next: layers after `linter add uses`, and `linter accept`, as a person decides
  lock(Arch(text), catalog.digests())    -- one that cannot be had: nothing is written, not even arch/
  write the spec

lock(arch, known):
  for each URL the spec (strict) names: known's digest, else the SHA-256 of what it answers now
  save Lock(SHA-256 of the text, those)
  -- `linter lock`: known = the last lock's, then the release's; `--update`: none

arch.locked():
  no lock → "there is no arch.lock: run `linter lock`"
  its spec's digest is not the text's → "arch.spec changed since it was locked: run `linter lock` if it is meant"

arch.project():
  read(arch.spec(), arch.modules(locked))

read(spec, modules):
  the first repository inside that the spec does not ignore → "<inner>/ is a Git repository of its own, …"
  the spec's languages, each read
  the outermost directories a language marks installed, among what is not ignored → "this is installed or built,
    …:\n  node_modules: 2 files …", at most ten, then "and N more", and the mending once
  the project: its root, its spec, the graph of its code (ignored not read, tests as tests), its untracked files

arch.lint(trust):
  modules = arch.modules(locked); project = read(spec, modules)
  host::lint(project, the rules loaded from modules, trust)   -- those that run programs, untrusted, not asked

arch.check(trust):
  report = arch.lint(trust)
  accepted.know(report)    -- each finding takes a problem accepted, if one is left: known; else new;
                           -- one accepted and left, whose rule was asked: "knows a problem that is gone: <path>: <message>"
  spec::format(text) ≠ text → a finding of arch/arch.spec: "is not written as `linter fmt` writes it"

accept:  save(arch.lint(Programs).all().collect::<Accepted>())
forget:  save(arch.check(Programs).accepted.iter().collect::<Accepted>())

add(arch, entries):
  modules as last locked
  text = the spec's, with spec::add of each entry's line; whether each was added
  a language entry whose name a language of the new spec has at another location → "arch.spec has `<name>` already: <there>"
  arch.rewrite(text)
  -- `linter add` relocks when it was locked before, and tells the checks that name an undeclared rule and the
  -- rules it added that no check uses, as `spec::Draft` answers them

readdress(arch, pairs): each quoted `from` becomes the quoted `to`; the text must read; arch.rewrite

describe(arch, name):   -- the spec strict, the modules as last locked
  a rule of that name → what its module says of itself
  else a language of that name → what its definition says
  else none

place(arch, path):      -- the spec strict, the modules as last locked
  the first language that reads path: File::Stem when it joins a file with its directory, else File::Plain
  none → File::Plain
```

## 5. Where the cases differ

- **Kinds of entry**: `Rule` and `Language` differ in their line (`rule "<name>" "<url>"`, `language "<url>"`),
  in what they say of themselves, in having an example, and in which reads files for `init`.
- **Locations**: a URL is locked, kept in the cache, downloaded when missing and checked against its digest; a
  path is read from the repository and never locked.
- **Origins**: a rule's finding may be accepted; what does not parse, the spec's own, an allowance without a
  reason, and what was accepted and is gone may not.
- **Where the repository is**: here, nowhere (`describe` and the architects go on without), or where 0.1.3 left
  it, which is refused to all but `upgrade`.
- **Catalogs**: a release answers; one built by hand is none; one that does not read is an error.

## Decided

- The cache downloads as well as keeps. This package never opens the network itself.
- `find` looks for `arch/arch.spec` first, and only then for `arch.spec`; `upgrade` moves the nearest whose
  `arch.spec` is not beside an `arch/arch.spec`, byte for byte, making `arch/`.
- A lock is taken from the spec read strictly, as checking reads it: a spec that names an undeclared rule is not
  locked. Writing it (`add`, `readdress`) reads it leniently, and formatting needs KDL only.
- `init` takes the digests of the release alone: a new spec has no lock before it.
- `describe` and `place` read the spec strictly, and the modules as last locked, or none.
- A check reads the lock once, and refuses one that is not of the spec's very text.
- An inner repository stops reading before the languages are read, and only the first is told; installed code is
  told after, the outermost of each, with how many files Git lists in it that the spec does not ignore.
- `run` is given only the rules asked, and a report says which were not; what was accepted of a rule not asked is
  never gone.
- `arch/arch.accepted`: a line is three quoted texts, the rule, the path, the message, none empty, in `Quoted` form;
  sorted, a problem found twice is two equal lines.
- The spec's own problem when it is not formatted says ``is not written as `linter fmt` writes it``, hinted
  `linter fmt`.
- A language of the catalog whose name the spec has at another location is refused, and nothing is written. A
  rule of a name the spec has is refused by `spec::add`'s reading of the new text, as any line that does not read.
- An entry not in the catalog is told by who asks: `linter add` says ``no rule or language is called `<name>` ``,
  and `init`, of a release without `cycles` or `versions`, ``there is no `<name>` ``.
