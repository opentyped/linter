# Concepts: what a rule stands on

A rule is a program that runs once for one spec line on one area of the spec. It reads the line, asks about the
repository, may run programs, and answers with findings or with a refusal. This SDK is everything the rule sees: it
offers no clock, no network, and no way to write. The linter is at the other end of the contract in `rule.wit`: the
rule is a WASM component that the linter calls, and that calls the linter back. Each concept below has one meaning
everywhere it appears, and is one type, whole in one file of `src/`; a part only its concept uses is beside it in
that file, as Location in `finding.rs`. A concept that has parts is a file and a directory of the same name,
`declaration.rs` and `declaration/`, one level deep as the spec allows. `lib.rs` names at the top what every rule
speaks of, `sdk::Path`, `sdk::Finding`, `sdk::Reference`; a rule imports a part by its module,
`sdk::declaration::Kind`, `sdk::name::Pattern`, and its code then says `Kind::Struct`.

## 1. The concepts

Format: **Name**: what it is, in one sentence. *Alone*: what it alone answers for. *Holds* … *Asked* … Every "needs"
is listed in section 3.

### At the top: where things are, and what a rule says back

- **Path**: where something is in the repository, written from the root, the root being the empty path. *Alone*:
  how paths are spelled. *Holds*: its text. *Asked*: `text`, `name`, `parent`, `join` (an empty part adds nothing),
  `inside(directory)` (where it is from there, when it is inside it).
  - **Glob** (`path::Glob`, of the package `path`): one path pattern, in which `*` never crosses `/` and `**` does.
    *Asked*: `matches(path)`, of a path's text. What the spec makes of one is the crate's own: `read`, in `path.rs`,
    the glob of a text or the sentence that it is no path, which Filter and Modules both use; and Filter's own
    `anywhere`, the same glob with `**/` in front when it has no `/`, which only its hint asks.
- **Line** (`position::Line`, the generic package's, named here as `sdk::Line`): a line number, counted from 1.
  *Asked*: `next`, `index` (from 0, to find it among a text's lines).
- **Symbol** (`symbol.rs`, `sdk::Symbol`): a declaration of the project as something names it: the struct `Wallet`
  in `src/wallet.rs`. *Holds*: its Kind, name and file's Path. A Declaration is named by one, and a Param, a
  Signature and a Resolution name one.
- **Refusal**: one sentence telling the spec's author why the line cannot be checked; the linter puts it after the
  line's number. Made from any text, as the refusals of `setting` are.
- **Finding**: one thing the rule found wrong. *Holds*: a Location, a message, a hint or none, and whether it is firm:
  what nothing lets off, neither a `linter:allow` comment nor an `except`. *Alone*: the
  wordings every rule shares, as constructors: `unmatched(glob)` ("no code is in", of the spec),
  `stray(path, allowed)` ("does not belong here", hint "what may be here: " and what is allowed), and
  `unformatted(path, command)` ("is not formatted", the command as hint). Any other finding is `at(path, line,
  message)` or `of_spec(message)`; `hint` and `hinted` add how to fix it, `firm` that nothing lets it off.
  - **Location** (in `finding.rs`, the crate's own): where a finding is, one of `Spec` (the linter gives it the line
    that asked) or `At(path, line or none)`.
- **Verdict**: what a rule answers for one line on one area: its Findings, or a Refusal.
- **Setting** (the `setting` crate's): one line of the spec, its name, arguments, properties and the lines inside,
  and which of them were read. It is the same type for who reads the spec and for the rule.
- **Area**: the part of the spec where the line is, and the files there. *Holds*: its `layer`; `beside`, the layers
  beside it, itself among them, each followed by those inside it, in spec order; `within`, the layers inside it the same
  way (all at the top); its `instances`; and the Paths of its `files` (Git ignoring none), `sources` (in a language the
  linter reads, tests aside) and `untracked`. Its fields have the words of the contract's request.

### `layer`: a layer of the spec, and how general it is

- **Layer**: a layer named as a path of names, the outermost first, the top being empty. *Alone*: "in a layer".
  *Asked*: `contains(other)` (`other`'s names begin with this one's), `depth`, `name` (its own), `below(depth)`
  (the names from that depth on); read from `runtime/host`, and written so; the crate alone asks `join(name)`, the
  layer of that name inside it.
- **Level** (the contract's, `files::Level`, given on as `layer::Level`): how general an instance is:
  `std < external < domain < entrypoint`, written as the spec writes it (in `contract.rs`).

### `name`: a name as written, and the globs of words that take it

- **Name**: a name as written, in its parts. *Asked*: `text`, `prefixes` (`std`, `std::process`, then the whole);
  the crate alone asks `opens(glob)` (it is `x*`, and the glob names some of `x`); it bears a name.
- **Pattern** (`name::Pattern`): globs of words as a spec writes them, each matched as words are, `|` and `*` inside
  one: of names, packages, file names and calls what a Glob is of paths. *Asked*: `find(it)` (the first glob that
  names a Bearer), `is_empty`; written as its globs joined by ", ".
- **Bearer** (`name::Bearer`): what bears a name a glob of the spec may take. *Asked*: `is_named(glob)`. A word as
  written (`str`) is named when the glob matches it whole, a Name when it names one of its prefixes; how a Target,
  an Origin and a Reference are is said with them, in `reference`.
- How one glob of words matches is `name/glob.rs`: `matches` (the whole text) and `reaches` (what starts so).

### `filter`: which of some files a rule looks at

- **Filter**: path globs joined by `|`, each trimmed and read once, when it is made, or none. *Alone*: the
  path-filter wording. *Asked*: `select(paths)`, the paths any glob takes in their order, all of them when there
  are none; `faults(paths)`, what is wrong with the spec, each glob that is no path or takes none of them, in the
  order written.

### `programs`: the programs a rule runs

- **Programs**: the programs the spec lets the rule run, run by the linter. *Holds*: the Root. *Asked*:
  `run(command) → Run | Refusal`.
- **Command**: a program to run, its arguments and the directory (a Path). Written as a shell has it.
- **Run**: a program that ran. *Holds*: the Command, the status (none when a signal ended it), what was printed, what
  was complained of (the crate's own: only `failure` reads it), and the Root. *Asked*: `failed` (any status but 0, or
  none), `locate(printed) → Path`, `failure() → Finding`.
- **Root** (the crate's own): where the repository is, as the programs that run in it see it. *Asked*:
  `locate(printed, directory)`.

### `declaration`: what a file declares

- **Declaration**: one thing a file declares, the file itself first. *Holds*: its Id, the Id of the one around it
  (its `parent`), its Symbol, its Span, whether public, and its Signature.
- **Id**: which declaration of the project one is; the linter numbers them all, across files, and only the crate
  makes one, from what the linter tells.
- **Kind** (the contract's): a declaration kind: file, module, class, struct, union, interface, trait, impl, enum,
  enum-member, type-alias, function, method, field, constant, variable, macro. *Asked*: `ALL`; written and read as a
  spec writes it, a word that is no kind refused with all of them.
- **Kinds**: kinds joined by `|`, as written. *Asked*: read from text, refusing the first word that is no kind;
  `any()`, which `*` means; `has(kind)`; written as they were.
- **Span**: the lines a declaration is on. *Holds*: its first Line and how many lines it has, test code inside it
  aside, as the linter counts them. *Asked*: `end`, the line after it as counted.
- **Param**: one parameter, the receiver never one. *Holds*: its name, its type as written, the Symbol of the
  project's type it is one of or none, and whether its type is from outside.
- **Signature**: what a declaration says beside its name, as written. *Holds*: its Params, what it returns (or a
  field's type), the Symbol of the project's type it makes, the Id of the type it is a member of, what it implements
  or extends, and its attributes; the Resolution of the type it is written for (an `impl`'s, a receiver's written
  outside its type) and, of an `impl`, of each it implements.

### `reference`: a name written, and where it leads

- **Reference**: a name written. *Holds*: its Line, Name, Origins, Target, the Path of the file that declares what
  it means or none, and whether an import says it. *Alone*: being the project's own, and how it is said: its
  Display. *Asked*: `packages` (those of its origins, then its own); it is a Bearer, named never when
  it is the project's own.
- **Target**: where a name leads, one of `File(path)`, `Namespace(paths)` (one file in each innermost instance),
  `Package(name)` (from outside), `Library` (the language's own), or `Unknown`. *Asked*: `files` (the one or the
  several; none for the other three), `package`; it is a Bearer.
- **Origin**: what a name stands for. *Holds*: its Name and its Target (`child_process.exec`, which leads to the
  package `child_process`). It is a Bearer.
- **Origins**: what one name stands for, one of these. *Asked*: `packages`; written as each name joined by "or".
- **Resolution** (`reference/resolution.rs`): what a name a declaration says of itself resolves to, as a Reference's
  does: the type an `impl` is for, a trait it implements. *Holds*: its Target, and the Symbol it names when the
  project declares that.
- A glob names a Target when it names the package it leads to; an
  Origin by its name, its target, or some of all it opens, as from outside; a Reference by the same, the opening
  only outside the project, or by one of its origins.

### `code`: one file as the linter reads its language

- **Code**: one file as the linter reads its language, test code left out. *Holds*: its Path. *Alone*: "every one
  there is". *Asked*: `declarations`, `pieces`, `references`, `says_each(kind) → Refusal or none`.
- **Shape** (the contract's): what a piece of code is: branch, arm, match, loop, closure, call, return, literal,
  comment.
- **Piece**: a piece of code inside a declaration, as the contract calls it. *Holds*: its Shape, its text (of a
  call, a literal or a comment; empty for the rest), the Id of its declaration, its first and last Line, whether an
  attribute says it, and where the piece it is in (its parent) is among its file's.
- **Pieces**: one file's pieces, in order. *Asked*: what a list is, and `parent(piece)`.

### `dependency` and `manifest`: what a package needs

- **Dependency**: one package a manifest depends on. *Holds*: the package's name, its version as written or none,
  Purpose, whether optional, Source, the name it inherits or none, and Line. *Asked*: `is_published` (from the
  registry and no peer).
- **Purpose**: what a dependency is needed for, one of `Unsaid`, `Use`, `Peer`, or `Other` (to be built, to be
  tested, or only through others).
- **Source**: where a dependency comes from, one of `Registry`, `Directory(path)`, `Address(text)`, `Inherited` (a
  workspace above that does not say), or `Other` (a package of this project by its name, or nowhere known).
- **Manifest**: a file that says what a package depends on. *Holds*: its Path. *Asked*: `dependencies` (its own,
  none through others), `replacements` (what it, or a workspace written in it, puts in place of others), `offers`.
- **Offer**: a dependency a workspace around a manifest offers to inherit. *Holds*: the workspace's Path, the name
  it gives it, and the Dependency.

### `file`: what is at a path

- **File**: what is at one path, a directory being a file as Unix has it. *Holds*: its Path, whether it is there (an
  ignored path is), whether it `is_code`, its Instances, its Package or none, and its `stem` (the Path of the
  directory its language has it be one with, `src/a` of `src/a.rs`) or none, the crate's own. *Asked*: `unit`
  (what its language compiles it with as one, by its path, `.` at the root), `home`, `text → text, none for what
  is not text, or Refusal`; the crate alone asks `claims`, what a path of the spec may name of it for Modules:
  each directory its unit is in, then its stem, then its unit, each with the module that is.
- **Package**: the package a path is in. *Holds*: the Path of the manifest that holds it, and whether that manifest
  `says_import_names`: of every dependency, the name code uses for it.
- **Home**: where a file is at home. *Holds*: the Path of its innermost instance and that of its package's manifest,
  each or none. *Alone*: together: files of one home are together.
- **Instance** (`file::Instance`): an instance of a layer that a file is in, the directory or file the layer's path
  matched. *Holds*: the whole Layer, named from the top, the instance's Path, and its Level or none.
- **Instances**: a file's instances, the outermost first, each of a layer inside that of the one before. *Asked*:
  what a list is, `innermost`, `layer` (the innermost one's, or the top where there is none).

### Modules: what a rule counts files as

- **Modules**: the modules path globs name, each directory or file one of them matches with all that is in it, as a
  layer's path names its instances. *Holds*: its Globs. *Asked*: read from the texts of a line, refusing the first that
  is no path; `of(file)`, of the file's claims: of its unit, each directory it is in (the outermost first), then its
  stem, then itself, the first a glob matches, a stem being what its file is named by; `faults(files)`, each glob that
  names none of theirs, as "no code is in".

### What the rule reaches

- **Repository**: the repository as the rule reads it, by path, for the whole run. *Alone*: a File is told once,
  and asked again it costs nothing. *Asked*: `file(path)`, `code(path)`, `manifest(path)`, `members(declaration)`,
  `languages`.
- **Languages** (`languages.rs`): the repository's languages, as the kinds they have. *Asked*:
  `admit(kinds, area)`.

### One rule program

- **serve** (`rule.rs`): what a rule answers the linter for one request: it reads the line, has the check judge
  it, and refuses what was left unread. `sdk::rule!(check)`, in the same file, makes a check the rule of its
  module: what it is, `doc` of its source, and what it answers, `serve(check, request)`. There is no Rule value:
  nothing would ask it more. `lib.rs` holds no code.

## 2. How the smaller make the larger

```
rule! ─ about, serve ─ Setting;  Area ─ Layer, Path;  Repository;  Programs;  Verdict
Repository
├─ File ─ Path, Instances ─ Instance ─ Layer, Path, Level;  Package ─ Path;  Home ─ Path
├─ Code
│   ├─ Declaration ─ Id, Symbol ─ Kind, Path;  Span ─ Line;  Signature ─ Param ─ Symbol;  Symbol;  Id;  Resolution
│   ├─ Pieces ─ Piece ─ Shape, Id, Line
│   └─ Reference ─ Line, Name, Origins ─ Origin ─ Name, Target;  Target ─ Path;  each a Bearer
│       Resolution ─ Target, Symbol
├─ Manifest ─ Dependency ─ Purpose, Source, Line;  Offer ─ Path, Dependency
└─ Languages ─ Kind, Kinds
Programs ─ Run ─ Command ─ Path;  Root
Verdict ─ Finding ─ Location ─ Path, Line;  Refusal
Filter ─ Glob, Path;  Finding        Modules ─ Glob, File, Finding        Kinds ─ Kind
Name ─ Pattern ─ Bearer;  glob      Path ─ Glob
```

## 3. The order

| Layer | Concepts | Uses |
|---|---|---|
| 0 | the contract (`contract.rs`, from `rule.wit`): Kind, Shape, Level, what the linter sends; Setting | — |
| 1 | Path, Glob, Line; Name, Pattern, Bearer (`name/`) | 0 |
| 2 | Refusal, Finding, Location, Verdict; Symbol | 0, 1 |
| 3 | Layer, Level's word; Filter; Programs, Command, Run, Root | 0–2 |
| 4 | Area; Instance, Instances (`file/`) | 0–3 |
| 4 | Declaration, Id, Kind's words, Kinds, Span, Param, Signature | 0–2, Resolution |
| 4 | Reference, Target, Origin, Origins, Resolution | 0–2 |
| 4 | Dependency, Purpose, Source, Manifest, Offer | 0, 1 |
| 5 | File, Home, Package | 0–4 |
| 5 | Code, Piece, Pieces; Languages | 0–4 |
| 6 | Repository; Modules | 0–5 |
| 7 | serve, `rule!` | all |

Each concept uses only the layers below it, its own parts, and, of a list, what it is a list of (Instances its
Instance); no other of its own layer. Every concept the linter sends is made from its record of the contract in its
own file. The files inside a concept's directory are its parts, and none of them uses the concept they are part of:
Instance and Instances know no File. A concept the contract declares, Kind, Shape and
Level, is named by the crate from `contract`, not through `declaration.rs`, `code.rs` or `layer.rs`, so that a part
that names it leads nowhere back.

Where a circle would have come in, and how each is avoided:
- A Pattern finds the glob that names a Reference, a Name, a Target or an Origin. So the Pattern takes any
  Bearer, and each of them says in its own file whether a glob names it: the Pattern, a part of `name/` beside
  Bearer, knows none of them, and Name, which has both as parts, uses them.
- A Glob is of paths, and a Path is what it takes; Filter and Modules use it, and Path does not. So it is the
  package `path`'s, takes a path's text, and the two know nothing of each other; `path.rs` only reads one.
- A Resolution is reference's, and holds the Symbol the project declares where it leads; a Signature holds
  Resolutions. As a part of `declaration/`, Symbol would have had declaration and reference use each other: it is
  below both, `symbol.rs`, and only declaration uses reference.
- An Offer holds the Dependency it offers. As a part of `dependency/` it would use the concept it is a part of, and
  `dependency.rs` and it would be a circle, as the check says: it is beside it, `offer.rs`.
- An Instance is of a Layer, and holds it. So Instance and Instances are not parts of `layer/`, which they use, but
  of `file/`: they are what a file is in, and know nothing of File.
- A Run turns printed text into a Path. Root does that, a part of Programs beside it, so Run does not need Programs.
- A File is kept by the Repository, which is above it: File is a value the Repository makes and keeps, and knows
  nothing of it.

No flow is a fixpoint. The only recursion is `Setting::unread`, which walks the lines inside a line; it ends because
lines nest only finitely deep.

## 4. Main flows

```
rule!(check) → the contract's two exports:

about: about(the source of lib.rs): its inner doc as syn reads it (`//!`, `/*! */`, `#![doc = …]`), each line
  one space less, joined by new lines; nothing when there is none; the spec's glossary is read alike

check(request): serve(check, request)                         -- one call, one request
  setting ← the line, read from JSON
  verdict ← check(setting, Area(request), Repository(), Programs(the root the linter tells))
  if verdict is a Refusal          → it, as it is
  else if setting.unread() is r    → r                       -- `cycles` has no property `max`
  else                             → the Findings, each told the linter as a path and a line

setting.unread():                                             -- the first unread part, in this order
  arguments not read     → "`<name>` takes no argument: <the first>"
  a property not read    → "`<name>` has no property `<key>`"
  lines inside not read  → "`<name>` has nothing inside it, not `<the first>`"
  else each line inside, unread

kinds ← text.parse::<Kinds>():
  for word in text split by "|": if no Kind is written so → Refusal("`<word>` is no kind: <every Kind, ', '>")

languages.admit(kinds, area):
  if area.sources is empty → none
  the first of kinds no language has → Refusal("no language here has a `<kind>`")

code.says_each(kind):
  if the linter says the file's language says each <kind>, or the file is in no language → none
  else Refusal("the language of <path> does not say each <kind> there is: give a `path`")

Filter::from(text):                                           -- each glob read once
  no text → no filter
  for text in it split by "|", trimmed: a Glob, or, when it is no path, why, as the finding of the spec
    "`<text>` is no path: <why>"

filter.select(paths): no filter → all of paths; else those any of its globs takes, in their order

filter.faults(paths): for each of its globs, in the order written:
  no path            → its finding
  takes none of them → Finding.unmatched(text), with the hint "`**/<text>` is in every directory" where that,
                       with no `/` in text, would take some
  else               → nothing

file.home(): the path of its innermost instance, and the manifest of its package, each or none
  file.home() == other.home() is "together": none and none are the same

reference.is_own:  its target is a File and its name has one part
reference said:    "`<name>`", then ", which is " and its origins' "`<name>`" joined by " or ", when it has some

pattern.find(it): the first glob that it is_named by
  str.is_named(glob):       the glob matches it, as words are
  name.is_named(glob):      a prefix of it is
  target.is_named(glob):    it leads to a package that is
  origin.is_named(glob):    its name is, its target is, or its name is `x*` and the glob names some of `x`
  reference.is_named(glob): not the project's own, and its name is, its target is, outside the project its name
                            opens it, or one of its origins is

dependency.is_published: its source is the registry and its purpose is no peer

file.text: the file as text; none when it is not text; Refusal("<path>: <why>") when it cannot be read, a path
  that is not there among them

root.locate(printed, directory):
  relative                                 → directory.join(printed): the directory itself when it is empty
  starting with the root and a "/"         → printed without them
  else                                     → as printed

programs.run(command):
  the linter runs it, or tells why it did not  → Refusal(why)
  Run(command, status, printed, complained, root)            -- a status of -1 is a signal's: none

run.failure():
  told   ← the first 20 lines of what it complained of, or of what it printed when that is nothing
  ended  ← "ended with status <n>" or "was ended by a signal"
  Finding.at(command's directory, none, "`<command>` <ended>:\n<told>")
```

Three rules, to show each step asks the thing that knows:

```
count declarations (each):
  kinds ← "*" is Kinds::any(), or else setting.argument().parse() and repository.languages().admit(kinds, area)
  filter ← Filter::from(setting.property("path"));  findings add filter.faults(area.sources)
  for path in filter.select(area.sources):
    code.says_each(each kind that is counted)?;  for d in code.declarations(): …

uses (asks outside its area):
  allowed ← the Layers the line names
  for path in area.files, for ref in repository.code(path).references(), for to in ref.target.files():
    there ← repository.file(to).instances
    if it is in another instance beside the file's own, and no allowed layer contains there.layer().below(depth)
      → findings add Finding.at(path, ref.line, "…`<ref.name>`")

rustfmt:
  for directory in area.instances:
    run ← programs.run(Command::new("cargo", the check's arguments, directory))?
    changed ← each line it printed that is not empty
    if run.failed() and changed is empty → findings add run.failure()
    for line in changed → findings add Finding.unformatted(run.locate(line), "cargo fmt --all")
```

## 5. Where cases differ

- **Rules.** Every rule has a source that begins with its comment, and a check of one signature. `serve` is the
  same for all of them. A rule differs only in the body of its check. To add one, write a new program: nothing else
  changes.
- **Languages** are the linter's: it says which kinds the project's languages have, which kinds a file's language
  says each of, and what a unit is. A new language changes the linter, and the SDK stays the same.
- **Closed choices**: where a name leads (Target), where a dependency comes from (Source), what it is needed for
  (Purpose), where a finding is (Location), and what a rule answers (Verdict). Each case holds only what it needs.
  What all cases are asked is answered by the choice itself. Adding a case touches only that choice, and its
  conversion from the contract.
- **What a glob names** is one interface, Bearer. A new thing a spec may name by a glob is one more of it, and
  `Pattern::find` takes it as it is.
- **Shared wordings** are constructors of Finding in one place. A rule never spells them itself. A new shared
  wording is one more constructor.
- **Kinds** and **Shapes** are each a closed table, the contract's. A new kind is one more row there, and one more
  word in `contract.rs`.

## Decided

- A spec line is a **Setting**, as the `setting` crate has it for both ends; **Line** means a line number.
- "What a written name means" is the file that declares it: the linter tells no more, and no rule asks more.
  "What it stands for" is an **Origin**, "where it leads" a **Target**.
- The linter is reached through the contract `rule.wit`, a component the linter calls: no JSON lines on standard
  input and output, and so no Linter, Request or Question of the SDK's own. A run is one call, `about` or `check`.
- A rule is no value: `rule!` has the contract's two exports call `doc` and `serve` with the rule's source and
  check. A `Rule` that only carried them to two methods would be a name more to read.
- The linter answers every question. The two answers that are the rule's to pass on are a text that cannot be read
  and a run that did not happen (the linter's why).
- How general an instance is, is the contract's own **Level**: the spec's is not linked here, and the contract's
  orders its cases as written, std first. Its word is written in `contract.rs`, one arm each, beside where
  wit-bindgen makes it of `rule.wit`: a type is read whole where it is declared, and the macro declares it there.
- **Kind** and **Shape** are the contract's enums: a copy of the SDK's would be the same seventeen kinds and nine
  shapes as the parsing crate's, twice. Their words are written in `contract.rs`, one arm each.
- A **Declaration** holds its **Symbol**, the kind, name and file other code names it by. Its **Signature** is one
  record, not a choice by kind: the linter gives the same fields of every kind, and which kinds have a type is the
  language's to say. The form of what a function makes (alone, optional, with an error) is not told, and no rule
  asks it.
- Ids number declarations across the project, as the linter does; what is directly in a declaration, and of a type
  what is written for it in other files, is asked of the Repository: `members`.
- A **Span** counts lines with test code aside, as the linter does; a **Piece** is on its first and last Line. A
  piece's text is one field, empty but for calls, literals and comments: a choice of shapes would be the parsing
  crate's shapes again. A piece's enclosing piece is its `parent`, as a declaration's is; a piece is a **Piece**, as
  the contract calls it, whose own `node` is the declaration it is in.
- The area's files are three lists of Paths. A glob that takes no file is "no code is in" whichever list it
  filtered, as requirements.md says it; what a list is called is not needed. The Area calls its lists, and the
  layers inside it, as the contract's request does: `sources`, `within`; a field is one word on both sides.
- An **Instance** holds the whole Layer it is of. The contract tells only the layer's own name, each instance the
  outermost first, so the crate names each inside the one before; a Layer that held one name would read as a
  layer and not be one. The contract says it as the crate does, a record `instance` with its `path`, which
  `files::instances` gives.
- A **Filter** reads each glob once, when it is made, and keeps a glob that is no path as its finding. What it
  takes and what is wrong with it are two questions, `select` and `faults`: a value holding both was taken apart
  by every rule on the line that got it.
- A file's text is text, none for what is not, or a refusal naming its path; a path that is not there, or a
  directory, cannot be read.
- A file's **stem** is the linter's to tell, as its instances are: the layout already knows which files are one
  with the directory of their name, and a rule that guessed it from an ending would be wrong for the next language.
  What Modules make of it, the shortest claim first, is the rule's side of what layers do with it.
- A file's unit is the linter's text, `.` at the root: its one reader writes it out, and a type that turned `.` into
  the empty path and back would answer nothing.
- Two files are together when they have one **Home**, a value, and not a predicate of a pair.
- `Root::locate` puts a relative path below its directory by `Path::join`: a path of this repository is never
  written with a `/` at its end, so the empty one, which `clippy` locates for an error in no place, is the
  directory itself, `apps/linter`, and no longer `apps/linter/` as when it was joined as text.
- What is left unread is refused by `setting`, naming the first unread part; its wordings are setting's.
- Kinds refuse the first word that is no kind, before any is admitted; `admit` refuses the first kind, in written
  order, no language has; `says_each` the first kind the rule counts that the file's language does not say each of.
- Name patterns are not split on `|` by the SDK: each glob a spec writes is matched whole, `|` inside it too. An
  Origin is matched by the prefixes of its name, as a reference is, and by its package.
- A **Pattern** is a part of **Name**, `sdk::name::Pattern`, with its **Bearer** and how one glob of words
  matches: rules match names, package names, file names and calls by it, and a pattern's globs are of names as a
  Glob of `path` is of paths. What a glob may name bears a name. `pattern` alone said no more than that it matches
  something, and beside a glob of paths nobody could tell which was which.
- The part of the spec a line is in, with its files, is an **Area**. In linting a place is where a file is in the
  layers, as the `place` command and the host's places say: one word for two things would mislead who knows
  either. A Scope is the spec's word for the paths an `ignore`, `tests` or `except` line names, so it is not that
  either.
- A dependency's version, Purpose and Source have the cases rules tell apart, and no more: a build, a test and what
  a package has only through others are one `Other` purpose; a package of this project and one nowhere known are
  one `Other` source; an inherited source holds no name, as `Dependency::inherited` has it; a version not written,
  or not known, is none.
- The spec lets `src/` have one level of directories. So a concept's parts are one directory, and subjects that
  would nest are siblings: `declaration/` and `reference/` beside `code/`, `name/` beside `reference/`,
  `dependency/` beside `manifest/`.
- A directory holds two parts or more. Offer, Languages and Symbol, each used beyond the concept it was under, are
  beside it: `offer.rs`, `languages.rs`, `symbol.rs`. Location, which only Finding uses, is in `finding.rs`. Reading a
  path glob as the spec does is a function, not a concept: `read` is beside Path, whose globs it reads, and
  `anywhere`, which only Filter's hint asks, is Filter's.
- What a name a declaration says of itself resolves to is a **Resolution**, a thing and no verb, and reference's: it
  is a name resolved, a Target and a Symbol. `rule.wit` calls its record `resolution` too; with that record renamed
  the contract is `opentyped:linter@0.6.0`, and a rule built for an earlier one is refused by its version.
- What no rule reads is the crate's own though the requirements tell it: a file's stem, read by its claims for
  Modules, and what a run complained of, read by its failure. `claims` is a method of File, not of Modules: a
  function of a File alone is the File's, as `free` holds.
- Left out, because no rule asks for them: the modules around a declaration, a member's type as text, the path a
  name is written in, the name of what a name means, the name code uses for a dependency or whether it is renamed,
  and which library a name leads into. Left to the linter: sorting findings and telling each once, exceptions, line
  numbers, which programs a rule may run and in which directories, and telling of an allowed program never run.
