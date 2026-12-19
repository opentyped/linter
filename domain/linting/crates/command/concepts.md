# The commands: concepts

This crate is a front desk. Callers ask at the desk, and the architecture below does the work. The desk has one
menu (the commands). It takes an order (a `Command` with its arguments), asks the architecture, and gives an
`Output` or an error. Two kinds of callers use the same menu: a person at the command line (`apps/linter`), and an
agent through its server (`apps/mcp`). The callers are those programs; this crate gives them the menu and the
outputs.

The architecture below is not designed here. This crate asks it for these:

- `arch::Arch`: the repository found from a directory, with its `root`, its spec's text and the files kept
  in `arch/`. `Arch::open` fails where there is no spec, `Arch::find` gives none. It reads and saves what is kept
  (`read`, `save`), gives the spec's text (`text`) and its current lock (`locked`: none, or one of another text, is
  a `NoLock`; a lock that cannot be read is an error). `rewrite` writes a new text of the spec. `root.path` takes a
  path as who asks writes it from where they are, and fails outside the root; `root.existing` also fails where nothing
  is.
- What of `arch` changes a repository: `Arch::init`, `add`, `replace` (other addresses for modules the spec names),
  `pin` (the lock of the spec, as what is known has it, a `DigestMap`; `save` keeps it) and `arch::upgrade` (moves a
  spec from before 0.1.4 into `arch/`).
- `arch::Linter`: the spec read with what it names, as it is locked (`locked`) or as it was last locked
  (`last_locked`). It reads the project (`repository`: a `host::Repository`, the `Spec` and its `graph::Graph`),
  gives what every check finds (`lint`) and that with what was accepted set aside and the spec held to its form
  (`check`), what a rule or language the spec names says of itself (`describe`), and a path as the languages see it
  (`file`).
- `arch::Catalog`: the release's rules and languages (`Entry`: name, kind, address, summary, `about`, `Example`).
  `Catalog::own` is none in a program built by hand, `Catalog::released` fails there.
- `host`: `Report`, what a check found: new findings, known ones, excepted ones, and the rules not asked;
  `narrow(paths)` keeps what is about the paths asked, and always what is about `arch/arch.spec`. `Trust` says
  whether rules that run programs are asked. `Places`: the layers each file of the graph is in, in the graph's
  order (`of(file)`, and iterated), with the files as layers see them (`files`).
- `spec`: `Spec` (its layers, checks, ignores, tests, modules; `finished()` where each check must name a rule it
  declares), `Layers` with `place(file)` (the `layer::Instance`s of a file, outermost first: layer, path, level, and its
  `chain`), `get(chain)`, `all()` (each layer with its chain, those inside it right after it) and `vacancies(files)`
  (each `layer::Vacancy`: a path of a layer no file is in, with its layer's chain); `Layer`, `layer::Chain` (names of
  layers one inside the other), `rule::Check`, `Glossary` (what arch.spec's own words say).
- `graph::Graph`: the files (each with its language, if one reads it), their nodes and references, the packages
  and what was ignored.

This crate does not place, check, lock, accept or fetch. It asks for each, and says what came of it.

## Decided where the requirements leave it open

- With no paths, `check` keeps all it found. A written path is joined to the caller's directory, and its `.` and
  `..` are removed; one outside the root is an error. A path is there when the repository has a file or a
  directory at it.
- In overview and gaps, ignored files are only counted ("not looked at"). They have no size, no use and no gap. The
  spec's three files are in the overview (`arch (3 files)`) but in no gap, and yet they are among the files a
  layer's path may match, and among the files of a directory in the gaps: `arch/` with a note beside them is not
  folded, and the note is said itself, `arch/notes.md`.
- The files in no layer, in the overview, go by their top directory, the root itself first, then by name.
- A layer's size counts every file in it, its inner layers' files too. A layer with no file has no size said. A use
  between a layer and a layer inside it is within one layer, so it is told nowhere. A layer it uses is named by its
  names from the outermost, joined with `/`, and those it uses go by name. A use of a package of the project whose
  file is not known (its manifest) counts as a use of the manifest's layer.
- The overview shows a level only where a layer says it; `place` and the gaps take a layer to be as general as the
  nearest around it that says so.
- `place` needs no current lock: it reads the languages as the last lock has them. Every other command that needs
  the lock needs it to be current for the spec as it is written.
- `upgrade` moves a spec from before 0.1.4 into `arch/` first, and only then needs the lock.
- `add` relocks whenever the spec was locked before it, and writes nothing when it adds nothing.
- Without a release, `init`, `catalog`, `add` and `upgrade` fail with the release's error: `this program was built
  by hand, and knows no release: …`.
- `add` says ``arch.spec names `x` now`` for each name it added, and `arch.spec names that already` once, when it
  added none. A spec whose lock cannot be read is an error, and not taken for one that is not locked: it would be
  left unlocked, and its lock lost.
- `accept` accepts all that a lint finds now, programs asked too: the new findings, and again those accepted
  before. `forget` keeps of what was accepted what a check still sets aside as known.
- A name of the gaps is counted once for each import of it. Plain lines go in the spec's order; files and
  directories by path; counted lines most first, and as many by name. Sections of layers with inner layers go by
  the layer's names as written (`apps/page`), a character at a time: `ui-kit` before `ui/x`.
- `describe` fails as a whole if one name can be read neither from the spec nor from the release, and when a name
  is neither a rule or language nor a word of arch.spec.
- Only place, check, catalog, describe and add have JSON of their own. Every other command's JSON is its text as a
  JSON string.
- `--max 0` is allowed: each section then shows only `and n more`.
- What is for the person is marked where the command is declared, as a `decision`: the commands accept, forget
  and upgrade, and the flag `update` of lock. An agent is offered neither, and a call of one, or with such a flag
  set to other than its default, is refused before the repository is looked for, naming what was asked as the
  person writes it: `` `lock --update` is for the person to decide: ask them ``.
- An error is the architecture's, as it is; the command line prints it on standard error after `error: `, with or
  without `--json`, and exits 2.

## 1. The concepts

**Values** (each a file of its module)

- `gaps::Extension`: what a file's name ends in: its extension, as relative-path tells it, with the dot before it
  (`.ts`), or its whole name if it has none (`Makefile`, `.gitignore`).
- `gaps::CountMap<K>`: how many there are of each `K`. It is iterated the most first, and those as many in their
  own order; it says itself on one line (`2 .ts, 1 .sql`), or a line each (`serde (4)`), and how many there are of
  one (`get`).
- `gaps::Section`: a title and the lines below it, in the order made. `cut(max)` keeps the first lines and adds
  `and n more`.
- `gaps::Fold`: chosen files as one line, folded: `Directory(path, CountMap<Extension>)` (`new/: 2 .ts, 1 .sql`), a
  directory that stands for all its files, or `File(path)` (`a.sh`). `Fold::all(chosen, all)` gives those of the
  chosen files, in the order they are shown: each largest directory, not the root, whose files in `all` are all chosen, and each other
  chosen file.
- `gaps::Hole`: where the spec has no layer for a file: `Outside` (in no layer at all), or `Inside(chain)` (in a
  layer that has layers inside it, and in none of them). It titles its section (`in no layer`, ``in `sdk`, and in
  no layer inside it``), and is ordered outside first, then by its chain as written, without writing it.
- `overview::Size`: how many files, and their lines (of files a language reads): `3 files, 7 lines`.
- `overview::Directory`: the directory at the top that a file is in: `Root` (`the root itself`) or `Top(name)`.
- `overview::Extent`: how much there is of a layer: its `Size`, and the instances its files are in.

How many lines a section of the gaps shows at most is a `usize`, whose default, 100, is said once, by `most()`
beside `Command`, for the command line and for the agent alike.

**The outputs** (each in the file of its command)

- `Output`: what a command gives when it is run. It says itself as text, serializes as its own data or else as that text, and
  answers `has_findings()`, which only a `Report` with a new finding is. Its cases:
  - `Message(text)`: the output of init, lock, fmt, accept, forget and upgrade.
  - `Report`: host's, of a check; `check::text` says it for a person, as a type of another crate cannot be given
    `Display` here.
  - `Overview`: the spec, whose layers it tells as nested, with an `Extent` and the layers it uses for each layer
    a file is in, a `Size` for each `Directory` of what is in no layer (`unlayered`), and how many files are
    ignored.
  - `Gaps`: the sections that are not empty, each cut; with none, `nothing: arch.spec has a place for all`.
  - `Placement`: where a file is or would be: its path, a `place::Enclosure` for each layer it is in (the layer as
    it encloses the file: its name and level, the instance, the checks of exactly that layer), the checks of no
    layer, and a `place::Exemption`, `Ignored` or `Test`, or none: why rules leave it out. JSON: `path`, `layers`
    (each `layer`, `within`, `to`), `everywhere`, `note`.
  - `Catalog(catalog::Lines)`: a `catalog::Line` per entry of the release (`subject`, `name`, and its summary,
    `is` in JSON), in columns as wide as the widest subject and name, two spaces apart.
  - `Descriptions`: a `Description` per name, in the order asked: its name, what it says, the release's `Example`
    if any, and its `Origin`: `Spec` (what the spec names, or arch.spec itself, says it) or `Release(why)` (the
    release's words: as the spec does not name it, or, with why, as what it names could not be read). Its `hint`
    says what that means: none, `to have it: linter add x`, or `this is the release's: what the spec names could
    not be read: why`. JSON: each `name`, `about`, `example` (`spec`, `findings`), and the hint as `note`.
  - `Addition`: what `add` did: the names `added`, whether it is `locked`, the rules it is still `lacking`, and the
    added names no line uses (`idle`); its `hint` says what to do next.

**The menu**

- `Command`: one case per command, with its arguments, declared once: the command line's grammar (clap) and the
  agent's tools (JSON Schema) are both read from it, with their words from its doc comments. Its schema marks what
  is for the person as a `decision`. `check --no-run` is a flag for a person; an agent's `no_run` is true unless it
  says otherwise (`leave_programs`). `gaps --max` is `most()` unless given. `run(directory, cache)` hands it to its
  verb.

**Processes (verbs)**

- One per command, each in its file: `Overview::of`, `Placement::of`, `check::check`, `Gaps::of`,
  `Descriptions::of`, `add::add`, `lock::relock`, `format::format` (fmt), `accept::accept`, `forget::forget`,
  `upgrade::upgrade`; init, catalog and `lock --update` are one call each, in their arm of `run`. `lock::relock`
  locks the spec keeping what is known (the last lock, and the release's digests); add, fmt and upgrade call it.
- The gaps' lines, each in its file under `gaps/`: `Hole::sections`, `layers::{undescribed, unchecked,
  vacancies}`, `languages::missing` (the extensions of files no language reads), and `imports::{unresolved,
  unlocated}` (a name told by its `head`: its first part, unless that is where its language begins from the package
  or the file itself).

## 2. How the smaller make the larger

```
Extension ─→ CountMap ─→ Fold ─→ Hole ─→ Section
             CountMap ─→ languages, imports;  Layers* ─→ layers ─→ Section* ─→ Gaps ─┐
Size ─→ Extent;  Size, Directory ─→ Overview ←─ Places*, Spec*, Graph*               │
Instance*, Check* ─→ place::{Enclosure, Exemption} ─→ Placement                      ├─→ Output
Entry* ─→ catalog::Line ─→ catalog::Lines;  Example*, Origin ─→ Description ─→ Descriptions
Spec* ─→ Addition;   Report* ─→ check::text;  Message                                ┘
lock::relock ←─ add, format, upgrade
Command ─→ run ─→ verbs ─→ Output ─→ apps/linter (Person), apps/mcp (Agent)   (* = from below)
```

## 3. The order

| Layer | Concepts | Uses |
|-------|----------|------|
| 0 below | `arch`, `host`, `spec`, `graph`, `download` | — |
| 1 values | `Extension`, `CountMap`, `Size`, `Directory` | 0 |
| 2 | `Section`, `Fold`, `Hole`, `Extent`, the gaps' lines, `place::{Enclosure, Exemption}`, `catalog::Line`, `Origin`, `Description` | 0, 1 |
| 3 outputs | `Overview`, `Gaps`, `Placement`, `catalog::Lines`, `Descriptions`, `Addition`, each made by its `of` from what is below; `check::text`; `Output` | 0–2 |
| 4 verbs | `lock::relock`; `format`, `accept`, `forget`, `check::check`, `add`, `upgrade` | 0, 3, `lock::relock` |
| 5 | `Command` and `run` | 0–4 |
| above | `apps/linter`, `apps/mcp` | `Command`, `Output` |

Every need, and none goes up or around:

- `Fold` needs `CountMap` and `Extension`; `Hole` needs `Fold` and `Section`; `languages::missing` needs `CountMap`
  and `Extension`; `Extent` needs `Size`.
- An output needs the values and what is below, and nothing of `Command`: where it is the work of its command,
  that work is its own `of`, in its file. `Output` needs the outputs, and asks `check::text` for a report's text.
- The verbs that write a spec need `lock::relock`. `run` needs the verbs and the outputs.
- The callers need `Command` and `Output`, and know nothing else of the crate. The agent's server knows what is for
  the person only by the mark in the schema.

Values know nothing of who uses them: `Section` does not know the gaps, `CountMap` does not know extensions,
`Command` does not know callers. How programs default for an agent, and how many lines the gaps show, is said where the
command is declared.

The files of values and outputs are at the crate's root, one per command, and in `gaps/` and `overview/` for the
parts of those two outputs: one directory under `src`, as the spec allows. `lib.rs` exports only `Command` and
`Output`.

Two things are as they are because they are below this crate, which does not change them:

- The overview and the gaps read each file with its layers by going through the graph's files and the `Places` side
  by side: `Places` keeps them in the graph's order, and gives them by a file's number. A `Places` that gave each
  file with its layers would end that.
- The overview reads the two files of a use (the file of what is named, or the file named where only that is
  known) as `graph::Links` does. `Links` cannot be asked in its place: it leaves out what is named of a file no
  language reads, which a manifest is, and a use of a package here counts as one of its manifest's layer. A
  `Graph` that gave the two files of a reference would be asked by both.

## 4. Main flows

```
linter (words, dir, cache):                           -- apps/linter
  command ← clap reads the words into Command          -- a bad word: clap's error, exit 2
  output ← command.run(dir, cache); on error e: print "error: e" on standard error; exit 2
  print (--json ? output as JSON : output as text)
  exit (output.has_findings ? 1 : 0)

agent (tool, arguments, cache):                       -- apps/mcp
  tools offered ← each tool of Command (and of the other domains) without what is marked a decision
  if the tool, or a flag set to other than its default, is a decision d: refuse "`d` is for the person to decide"
  command ← serde reads { tool: arguments } into Command
  give command.run(directory, cache) as text, or the error's text

check(paths, trust):
  arch ← Arch.open(dir)                                  -- no spec
  within ← each path p: arch.root.existing(p)            -- outside, or not there
  report ← Linter.locked(arch).check(trust); report.narrow(within)   -- not locked
  Report(report)

Overview.of(arch):
  repository ← Linter.locked(arch).repository()           -- not locked
  places ← Places(spec, graph)                           -- each file placed once
  for each file f with its places, of lines(f):
    no places → unlayered[Directory(f)].add(lines)
    each place p: extents[p.chain].add(p.path, lines)
  for each reference r, not of a test, to a node or to a file (from, to):
    parting(places[from], places[to]) = (a, b) → uses[a] += b
  ignored ← how many files the spec ignores

Gaps.of(arch, max):
  repository ← Linter.locked(arch).repository(); places ← Places(spec, graph)
  described ← each file with its places, but the spec's three
  all ← the path of every file, the spec's three too
  sections ← Hole.sections(layers, described, all)       -- by hole, outside first; Fold.all(chosen, all)
           + [undescribed, unchecked, vacancies, languages.missing, unresolved imports, unlocated imports]
  Gaps(sections not empty, each cut(max))

Placement.of(arch, written):
  path ← arch.root.path(written); places ← spec.layers.place(Linter.last_locked(arch).file(path))
  layers ← each place p, an Enclosure: (name [level], p.path, checks of exactly p.chain)
  Placement(path, layers, checks of the top, Exemption: ignored, else test, else none)

Descriptions.of(dir, names):
  arch ← Arch.find(dir), or none; catalog ← Catalog.own(), or none
  each name n:
    n is "arch.spec"                   → glossary text, Origin Spec
    Linter.last_locked(arch) describes n as words → words, the release's example, Spec
    arch names nothing called n, release has n → release's words and example, Release(none)
    reading what arch names fails (why), release has n → release's words and example, Release(why)
    it fails, and the release has nothing → the error
    else a word of arch.spec           → what the glossary says of it, Spec; else the error
      ``no rule or language, and no word of arch.spec, is called `n` ``

add(names):
  catalog ← Catalog.released(); each n: catalog.get(n), else ``no rule or language is called `n` ``
  locked ← arch.locked() is a lock                         -- one that cannot be read: its error
  new ← arch.add(entries); if locked: lock.relock(arch)
  Addition.of(the names new, locked, the spec as written)  -- lacking: what its checks use it does not name;
                                                            -- idle: added rules no check uses; hint: what next

lock: update ? arch.save(arch.pin(nothing known)) : lock.relock(arch)     -- "locked"
fmt:  format.format: arch.rewrite(spec.format(text)) is nothing new → "it is written so already";
      else relock → "written in its form, and locked"
init: arch.init(dir, Catalog.released(), cache) → the text it wrote
accept: accepted ← all Linter.locked(arch).lint(programs) finds but the firm; save it → "n problems are accepted",
        and ", and m are not: nothing lets them off, so fix them" where m are firm
forget: left ← what Linter.locked(arch).check(programs) knows as accepted; save it → "n problems are still accepted"

upgrade(dir):
  moved ← arch.upgrade(dir); arch ← Arch.open(dir); arch.locked()
  each address a the spec names, with counterpart(a) in this release, of a release beside it:
    the release has it → pairs += (a, counterpart)
    else               → "{version} has no {file}: {a} stays"
  arch.replace(pairs); lock.relock(arch)
  "{pairs} of {version} now, and locked", "it is in arch/ now, with what is beside it" if moved, then what stays
```

## 5. Where the cases differ

- **Commands.** Every command has a case of `Command`, an arm in `run`, and a file of its own where its work is
  more than one call, and an output: `Message`, or a type of its own in its file. A new command is one case, one
  arm, one file, and an output case where it has data of its own. Callers do not change: both read the new
  declaration.
- **Callers.** Both read a `Command` from the same declaration and deliver an `Output`. They differ in what they
  read (words or JSON), in how programs default, in whether they refuse decisions, and in how they deliver. A
  decision is marked once, in the declaration; the agent's server reads the mark, for any tool.
- **Outputs.** Every output says itself as text and serializes. Only a `Report` can have findings. The JSON is the
  output's own data, never wrapped; `Message`, `Overview` and `Gaps` give their text.
- **Gaps.** Each section is a title in `Gaps::of` and the function that gives its lines. Files are folded by
  `Fold::all`; counted lines come from a `CountMap`. `Section` owns the cut. A new gap is one line in
  the list, and its function.
- **Descriptions.** What differs between them is whose words they are, an `Origin` of two, the release's with
  why or without; it decides the hint, in the text and in the JSON.
- **Errors.** They are the architecture's, or this crate's in words, as `anyhow` errors. The exit code 2 does not
  depend on which it is.
