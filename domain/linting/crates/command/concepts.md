# The commands: concepts

This crate is a front desk. Callers ask at the desk, and the architecture below does the work. The desk has one
menu (the commands). It takes an order (a `Command` with its arguments), asks the architecture, and hands back an
`Answer` or an error. Two kinds of callers use the same menu: a person at the command line (`apps/linter`), and an
agent through its server (`apps/mcp`). The callers are those programs; this crate gives them the menu and the
answers.

The architecture below is not designed here. This crate asks it for these:

- `arch::Arch`: the repository found from a directory, with its root (`folder`), its spec's text and the files kept
  in `arch/`. `Arch::open` fails where there is no spec, `Arch::find` gives none. It reads and saves what is kept
  (`read`, `save`), gives the spec (`spec`), the current lock (`locked`, an error when there is none or the spec
  changed since), the project read with it (`project`, an `arch::Repository`: the `Spec` and its `graph::Graph`),
  what every check finds (`lint`), and that with what was accepted set aside and the spec held to its form
  (`check`). `rewrite` writes a new text of the spec. `folder.path` takes a path as who asks writes it from where
  they are, and fails outside the root; `folder.existing` also fails where nothing is.
- Functions of `arch` that change a repository: `init`, `add`, `readdress`, `upgrade` (moves a spec from before
  0.1.4 into `arch/`) and `pin` (the lock of the spec, as what is known has it, a `DigestMap`; `save` keeps it). `arch::place` places a path as the last
  lock has its languages; `arch::describe` gives what a rule or language the spec names says of itself.
- `arch::Catalog`: the release's rules and languages (`Entry`: name, kind, address, summary, `about`, `Example`).
  `Catalog::own` is none in a program built by hand, `Catalog::released` fails there.
- `arch::Report`: what a check found: new findings, known ones, excepted ones, and the rules not asked;
  `narrow(paths)` keeps what is about the paths asked, and always what is about `arch/arch.spec`. `Trust` says
  whether rules that run programs are asked.
- `spec`: `Spec` (its layers, checks, ignores, tests, modules), `Layers` with `place(file)` (the `Place`s of a
  file, outermost first: layer, instance, level), `inside(chain)` and `unmatched(files)`; `Layer`, `Chain` (names of
  layers one inside the other), `Check`, `Draft` (a spec as written, read without its modules), `Glossary` (what
  arch.spec's own words say).
- `graph::Graph`: the files (each with its language, if one reads it), their nodes and references, the packages
  and what was ignored.

This crate does not place, check, lock, accept or fetch. It asks for each, and says what came of it.

## Decided where the requirements leave it open

- With no paths, `check` keeps all it found. A written path is joined to the caller's directory, and its `.` and
  `..` are removed; one outside the root is an error. A path is there when the repository has a file or a
  directory at it.
- In overview and gaps, ignored files are only counted ("not looked at"). They have no size, no use and no gap. The
  spec's three files are in the overview (`arch (3 files)`) but in no gap, and yet they are among the files a
  layer's path may match.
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
  added none. A spec whose lock cannot be read counts as not locked.
- `accept` accepts all that a lint finds now, programs asked too: the new findings, and again those accepted
  before. `forget` keeps of what was accepted what a check still sets aside as known.
- A name of the gaps is counted once for each import of it. Plain lines go in the spec's order; files and
  directories by path; counted lines most first, and as many by name. Sections of layers with inner layers go by
  the layer's names as written (`apps/page`).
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

- `gaps::Max`: how many lines a section of the gaps shows at most. Its default, 100, is said once, for the
  command line and for the agent alike.
- `gaps::Ending`: what a file's name ends in, from its last dot (`.ts`), or its whole name if it has none
  (`Makefile`).
- `gaps::CountMap<K>`: how many there are of each `K`. It is iterated the most first, and those as many in their
  own order; it says itself on one line (`2 .ts, 1 .sql`), or a line each (`serde (4)`).
- `gaps::Section`: a title and the lines below it, in the order made. `cut(max)` keeps the first lines and adds
  `and n more`.
- `gaps::Entry`: one line of files in a section: `Directory(path, CountMap<Ending>)` (`new/: 2 .ts, 1 .sql`) or
  `File(path)` (`a.sh`). `Entry::fold(chosen, all)` gives the entries for the chosen files, by path: each largest
  directory, not the root, whose files in `all` are all chosen, and each other chosen file.
- `gaps::Hole`: where the spec has no layer for a file: `Top` (in no layer), or `Inside(chain)` (in a layer that has
  layers inside it, and in none of them). It titles its section (`in no layer`, ``in `sdk`, and in no layer inside
  it``).
- `overview::Size`: how many files, and their lines (of files a language reads): `3 files, 7 lines`.
- `overview::Top`: where a file is at the top: `Root` (`the root itself`) or `Directory(name)`.
- `overview::Extent`: how much there is of a layer: its `Size`, and the instances its files are in.
- `chains`: the chain of each layer a file is in (`of_places`), and each layer of a spec with its chain, those
  inside it right after it (`of_layers`).

**The answers** (each in the file of its command)

- `Answer`: what a command gives back. It says itself as text, serializes as its own data or else as that text, and
  answers `has_findings()`, which only a `Report` with a new finding is. Its cases:
  - `Message(text)`: the answer of init, lock, fmt, accept, forget and upgrade.
  - `Report`: the architecture's, of a check; `check::write` says it for a person, as a foreign type cannot be given
    `Display` here.
  - `Overview`: the spec, whose layers it tells as nested, with an `Extent` and the layers it uses for each layer
    a file is in, a `Size` for each `Top` of what is in no layer, and how many files are ignored.
  - `Gaps`: the sections that are not empty, each cut; with none, `nothing: arch.spec has a place for all`.
  - `Placement`: where a file is or would be: its path, a `place::Layer` for each layer it is in (its name and
    level, the instance, the checks of exactly that layer), the checks of no layer, and a `Note`, `Ignored` or
    `Test`, or none. JSON: `path`, `layers` (each `layer`, `within`, `to`), `everywhere`, `note`.
  - `Catalog(catalog::Lines)`: a `catalog::Line` per entry of the release (`subject`, `name`, and its summary,
    `is` in JSON), in columns.
  - `Descriptions`: a `Description` per name, in the order asked: its name, what it says, the release's `Example`
    if any, and its `Origin`: `Spec` (what the spec names, or arch.spec itself, says it), `Release` (the spec does
    not name it: `to have it: linter add x`) or `Failure(why)` (the release's words, as reading what the spec names
    failed: `this is the release's: what the spec names could not be read: why`). JSON: each `name`, `about`,
    `example` (`spec`, `findings`), `note`.
  - `Addition`: what `add` did: the names `added`, whether it is `locked`, the rules it still `lacks`, and the added
    names no line uses (`idle`); it says what to do next.

**The menu**

- `Command`: one case per command, with its arguments, declared once: the command line's grammar (clap) and the
  agent's tools (JSON Schema) are both read from it, with their words from its doc comments. Its schema marks what
  is for the person as a `decision`. `check --no-run` is a flag for a person; an agent's `no_run` is true unless it
  says otherwise (`leave_programs`). `run(directory, cache)` hands it to its verb.

**Processes (verbs)**

- One per command, each in its file: `Overview::of`, `Placement::of`, `check::check`, `Gaps::of`,
  `Descriptions::of`, `add::add`, `lock::relock`, `form::write` (fmt), `accept::accept`, `forget::forget`,
  `upgrade::upgrade`; init, catalog and `lock --update` are one call each, in their arm of `run`. `lock::relock`
  locks the spec keeping what is known (the last lock, and the release's digests); add, fmt and upgrade call it.
- The gaps' lines: `Hole::sections`, `layers::{undescribed, unchecked, unmatched}`, the unread endings, and
  `imports::{unresolved, unlocated}` (a name told by its `head`: its first part, unless that is where its language
  begins from the package or the file itself).

## 2. How the smaller make the larger

```
Ending ─→ CountMap ─→ Entry ─→ Hole ─→ Section ←─ Max
          CountMap ─→ imports, unread;  chains ─→ layers ─→ Section* ─→ Gaps ──────────┐
Size ─→ Extent;  Size, Top ─→ Overview ←─ chains, Spec*, Graph*                         │
Place*, chains ─→ place::Layer, Note ─→ Placement                                       ├─→ Answer
Entry* ─→ catalog::Line ─→ catalog::Lines;  Example* ─→ Description ─→ Descriptions     │
Draft* ─→ Addition;  Report*;  Message                                                  ┘
lock::relock ←─ add, form, upgrade
Command ─→ run ─→ verbs ─→ Answer ─→ apps/linter (Person), apps/mcp (Agent)   (* = from below)
```

## 3. The order

| Layer | Concepts | Uses |
|-------|----------|------|
| 0 below | `arch`, `spec`, `graph`, `source` | — |
| 1 values | `Max`, `Ending`, `CountMap`, `Size`, `Top`, `chains` | 0 |
| 2 | `Section`, `Entry`, `Hole`, `Extent`, the gaps' lines, `place::{Layer, Note}`, `catalog::Line`, `Origin`, `Description` | 0, 1 |
| 3 answers | `Overview`, `Gaps`, `Placement`, `catalog::Lines`, `Descriptions`, `Addition`, each made by its `of` from what is below; `check::write`; `Answer` | 0–2 |
| 4 verbs | `lock::relock`; `form`, `accept`, `forget`, `check::check`, `add`, `upgrade` | 0, 3, `lock::relock` |
| 5 | `Command` and `run` | 0–4 |
| above | `apps/linter`, `apps/mcp` | `Command`, `Answer` |

Every need, and none goes up or around:

- `Section` needs `Max`; `Entry` needs `CountMap` and `Ending`; `Hole` needs `Entry`, `Section` and `chains`;
  `Extent` needs `Size`.
- An answer needs the values and what is below, and nothing of `Command`: where it is the work of its command,
  that work is its own `of`, in its file. `Answer` needs the answers, and asks `check::write` for a report's text.
- The verbs that write a spec need `lock::relock`. `run` needs the verbs and the answers.
- The callers need `Command` and `Answer`, and know nothing else of the crate. The agent's server knows what is for
  the person only by the mark in the schema.

Values know nothing of who uses them: `Section` does not know the gaps, `CountMap` does not know endings, `Command`
does not know callers. How programs default for an agent is said where `check` is declared.

The files of values and answers are at the crate's root, one per command, and in `gaps/` and `overview/` for the
parts of those two answers. `lib.rs` exports only `Command` and `Answer`.

## 4. Main flows

```
linter (words, dir, cache):                           -- apps/linter
  command ← clap reads the words into Command          -- a bad word: clap's error, exit 2
  answer ← command.run(dir, cache); on error e: print "error: e" on standard error; exit 2
  print (--json ? answer as JSON : answer as text)
  exit (answer.has_findings ? 1 : 0)

agent (tool, arguments, cache):                       -- apps/mcp
  tools offered ← each tool of Command (and of the other domains) without what is marked a decision
  if the tool, or a flag set to other than its default, is a decision d: refuse "`d` is for the person to decide"
  command ← serde reads { tool: arguments } into Command
  give command.run(directory, cache) as text, or the error's text

check(paths, trust):
  arch ← Arch.open(dir)                                  -- no spec
  within ← each path p: arch.folder.existing(p)          -- outside, or not there
  report ← arch.check(trust); report.narrow(within)      -- not locked
  Report(report)

Overview.of(arch):
  repository ← arch.project()                            -- not locked
  places ← each file f: spec.layers.place(f)             -- each file once
  for each file f with its places, of lines(f):
    no places → tops[Top(f)].add(lines)
    each place p, chain c of chains.of_places: extents[c].add(p.instance, lines)
  for each reference r, not of a test, to a node or to a file (from, to):
    parting(places[from], places[to]) = (a, b) → uses[a] += b
  ignored ← how many files the spec ignores

Gaps.of(arch, max):
  repository ← arch.project(); files ← its files but the spec's three
  sections ← Hole.sections(layers, files)                -- by hole, top first; Entry.fold(chosen, files)
           + [undescribed, unchecked, unmatched, unread endings, unresolved imports, unlocated imports]
  Gaps(sections not empty, each cut(max))

Placement.of(arch, written):
  path ← arch.folder.path(written); places ← spec.layers.place(arch.place(path))
  layers ← each place with its chain: (name [level], instance, checks of exactly that chain)
  Placement(path, layers, checks of the top, Note: ignored, else test, else none)

Descriptions.of(dir, names):
  arch ← Arch.find(dir), or none; catalog ← Catalog.own(), or none
  each name n:
    n is "arch.spec"                   → glossary text, Origin Spec
    arch describes n as words          → words, the release's example, Spec
    arch names nothing called n, release has n → release's words and example, Release
    reading what arch names fails (why), release has n → release's words and example, Failure(why)
    it fails, and the release has nothing → the error
    else a word of arch.spec           → what the glossary says of it, Spec; else the error
      ``no rule or language, and no word of arch.spec, is called `n` ``

add(names):
  catalog ← Catalog.released(); each n: catalog.get(n), else ``no rule or language is called `n` ``
  locked ← arch.locked() is fine
  new ← arch.add(entries); if locked: lock.relock(arch)
  Addition.of(the names new, locked, the spec as written)  -- lacking: what its checks use it does not name;
                                                            -- idle: added rules no check uses

lock: update ? arch.save(arch.pin(nothing known)) : lock.relock(arch)     -- "locked"
fmt:  form.write: arch.rewrite(spec.format(text)) is nothing new → "it is written so already";
      else relock → "written in its form, and locked"
init: arch.init(dir, Catalog.released(), cache) → the text it wrote
accept: accepted ← all arch.lint(programs) finds; save it → "n problems are accepted"
forget: left ← what arch.check(programs) knows as accepted; save it → "n problems are still accepted"

upgrade(dir):
  moved ← arch.upgrade(dir); arch ← Arch.open(dir); arch.locked()
  each address a the spec names, with counterpart(a) in this release, of a release beside it:
    the release has it → pairs += (a, counterpart)
    else               → "{version} has no {file}: {a} stays"
  arch.readdress(pairs); lock.relock(arch)
  "{pairs} of {version} now, and locked", "it is in arch/ now, with what is beside it" if moved, then what stays
```

## 5. Where the cases differ

- **Commands.** Every command has a case of `Command`, an arm in `run`, and a file of its own where its work is
  more than one call, and an answer: `Message`, or a type of its own in its file. A new command is one case, one
  arm, one file, and an answer case where it has data of its own. Callers do not change: both read the new
  declaration.
- **Callers.** Both read a `Command` from the same declaration and deliver an `Answer`. They differ in what they
  read (words or JSON), in how programs default, in whether they refuse decisions, and in how they deliver. A
  decision is marked once, in the declaration; the agent's server reads the mark, for any tool.
- **Answers.** Every answer says itself as text and serializes. Only a `Report` can have findings. The JSON is the
  answer's own data, never wrapped; `Message`, `Overview` and `Gaps` give their text.
- **Gaps.** Each section is a title in `Gaps::of` and the function that gives its lines. Files are folded into
  entries by `Entry::fold`; counted lines come from a `CountMap`. `Section` owns the cut. A new gap is one line in
  the list, and its function.
- **Descriptions.** What differs between them is whose words they are, an `Origin` of three; it decides the note,
  in the text and in the JSON.
- **Errors.** They are the architecture's, or this crate's in words, as `anyhow` errors. The exit code 2 does not
  depend on which it is.
