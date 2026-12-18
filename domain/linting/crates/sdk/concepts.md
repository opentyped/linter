# Concepts: what a rule stands on

A rule is a program that runs once for one spec line on one place. It reads the line, asks about the repository,
may run programs, and answers with findings or with a refusal. This SDK is everything the rule sees: it offers no
clock, no network, and no way to write. The linter sits at the other end of the rule's standard input and output.
Each concept below has one meaning everywhere it appears.

## 1. The concepts

Format: **Name**: what it is, in one sentence. *Alone*: what it alone answers for. *Holds* … *Asked* … Every "needs"
is listed in section 3.

### `path`: where things are (values)

- **Path**: where something is in the repository, written from the root, the root being the empty path. *Alone*:
  how paths are spelled and compared. *Holds*: its segments. *Asked*: `join`, `parent`, `name`, `starts_with(dir)`
  (segment by segment), `is_root`, `text`.
- **Paths**: a list of paths. *Asked*: what lists do, and `matching(glob)`.
- **Line**: a line number, counted from 1.
- **Span**: the stretch of lines something covers. *Holds*: its first and last Line. *Asked*: `count`.
- **Glob**: one path pattern, trimmed, in which `*` never crosses `/` and `**` does. *Alone*: whether a path
  matches. *Asked*: `parse(text) → Glob | why it is no path`, `matches(path)`, `anywhere()` (the glob with `**/` in
  front), `has_slash`, `text`.
- **Unit**: what a language compiles as one, a file or a directory. *Holds*: its Path. *Asked*: `text`, which is `.`
  at the root.
- **Root**: where the repository is on the machine. *Alone*: turning a path a program printed into a Path. *Asked*:
  `locate(printed, ran_in) → Path`.

### `verdict`: what a rule says back (values)

- **Refusal**: one sentence telling the spec's author why the line cannot be checked; the linter puts it after the
  line's number.
- **Location**: where a finding is, one of `Spec` (the spec itself; the linter gives it the line that asked) or
  `At(path, line or none)`.
- **Finding**: one thing the rule found wrong. *Holds*: a Location, a message, and advice or none. *Alone*: the
  wordings every rule shares, as constructors: `no_path(glob text, why)` and `nowhere(glob text, noun, hint)`, both
  at `Spec`; `misplaced(path, allowed)` ("does not belong here", advice "what may be here: " and the allowed entries
  as written, joined by ", "); `unformatted(path, command)` ("is not formatted", the command as advice). Any other
  finding is `at(location, message, advice)`.
- **Findings**: a list of findings.
- **Verdict**: what a rule answers for one line on one place, one of `Findings` or `Refusal`.

### `spec`: what the rule is run for

- **Layer**: a layer named as a path of names, the outermost first, the top being empty. *Alone*: "in a layer".
  *Asked*: `contains(other)` (`other`'s names begin with this one's, in order), `is_top`, `join`, `parent`, `text`.
- **Generality**: how general an instance is: `std < external < domain < entrypoint`, the most general first.
- **Kind**: a declaration kind as a spec writes it: file, module, class, struct, union, interface, trait, impl,
  enum, enum-member, type-alias, function, method, field, constant, variable, macro. This table is the only list of
  kinds.
- **Kinds**: kinds joined by `|`, as written. *Asked*: `parse(text) → Kinds | Refusal`, which refuses the first word
  that is no kind (``` `foo` is no kind: file, module, … ```); `each`; `has(kind)`; `written`.
- **Directive**: one line of the spec, as the field names a line of a configuration. *Holds*: its name, arguments,
  properties and the directives inside it, and which of them were read. *Alone*: how a line is read, and how what
  was left unread is refused. *Asked*: `name`, `argument(i)`, `arguments`, `property(key)`, `lines`, `unread() →
  Refusal or none`.
- **Listing**: the place's files of one sort, by path. *Holds*: its sort (`all`, Git ignoring none; `code`, the files
  in a language the linter reads, tests aside; `untracked`, those Git does not track yet) and its Paths. *Asked*:
  `paths`, `noun` ("file", "code", "untracked file").
- **Filter**: path globs joined by `|`, each trimmed, or no filter. *Alone*: the path-filter wording. *Asked*:
  `parse(text or none)`, `select(listing) → Selection`.
- **Selection**: what a filter took from a listing. *Holds*: the Paths taken and the Findings the filter's globs
  earned.
- **Place**: the part of the spec where the line is. *Holds*: its `layer` (full; empty at the top); `beside`, the
  layers beside it, itself among them, each followed by those inside it, relative to its parent and in spec order;
  `inside`, the layers inside it the same way, relative to itself (all of them at the top); its `instances`, a Paths;
  and its three Listings `files`, `code`, `untracked`.

### `program`: a program run (values)

- **Command**: a program to run in a directory. *Holds*: the program, its arguments, and the directory (a Path).
  *Asked*: `text`, the program and its arguments as written.
- **Exit**: how a run ended. *Holds*: the Command, the status (none when a signal ended the run), what was printed,
  what was complained of, and the Root it is read against. *Asked*: `failed` (any status but 0, or none),
  `locate(printed) → Path`, `failure() → Finding`.

### `code`: what a file in a language declares

- **Language**: one language the linter reads, sent by the linter as data. *Holds*: its name, whether the files of a
  directory are one namespace, the Kinds it has, and the Kinds of which it says each one there is. *Asked*:
  `has(kind)`, `says_each(kind)`, `namespace`.
- **Languages**: the project's languages. *Asked*: `has(kind)`, `admit(kinds, place) → Refusal or none`.
- **Symbol**: what a written name means, a name declared in a file. *Holds*: the file's Path and the name.
- **Type**: a declaration of the project used as a type. *Holds*: its Kind and Symbol.
- **Param**: one parameter, the receiver never one. *Holds*: its name, its type as written, its Type or none, and
  whether that type is from outside.
- **Return**: the project's type a function returns. *Holds*: its Type and its form, `alone`, `optional` or
  `fallible`.
- **Signature**: what a declaration is typed with, one of `Callable(params, returns as written, Return or none)` for
  a function or method, `Typed(type as written)` for a field, or `Untyped` for every other kind.
- **Declaration** (entity, id = its number in its file): one thing a file declares. *Holds*: its Kind, name, file,
  Span, whether public, Signature, the Type it is a member of or none, what it implements or extends as written, its
  attributes as written, the id of the declaration around it, and the ids directly inside it.
- **Declarations**: one file's declarations, the first being the file itself. *Asked*: `get(id)`, `file`,
  `of_kinds(kinds)`, `inside(declaration)`.
- **Shape**: what a piece of code is: branch, arm, match, loop, closure, call, return, literal, comment. This table is
  the only list of shapes.
- **Node** (entity, id = its number in its list): a piece of code. *Holds*: its Shape, text, Span, the id of the node
  around it, the id of its Declaration, and whether it is inside an attribute.
- **Nodes**: one file's nodes. *Asked*: `get(id)`, `of_shape(shape)`.
- **Target**: where a name leads, one of `File(path)`, `Namespace(paths)` (one file in each innermost instance),
  `Package(name)` (from outside), `Library` (the language's own), or `Unknown`. *Asked*: `files` (the one file or
  the several; none for the other three), `package` (the name, for `Package` only), `in_project` (`File` or
  `Namespace`).
- **Origin**: what a name stands for. *Holds*: its text and its Target (`child_process.exec`, which leads to package
  `child_process`).
- **Reference**: a name written, as the field calls it. *Holds*: its Line, text, where each part ends, whether it is
  an import, the Path of the file that declares what it means or none, its Target, and its Origins. *Alone*: being the project's own, and how it is said.
  *Asked*: `prefixes` (`std`, `std::process`, then the whole), `is_own`, `packages`, `files`, `said`.
- **References**: one file's references. *Asked*: `imports`.
- **Pattern**: name globs joined by `|`, each trimmed, matched as words are, `*` standing for any text. *Alone*:
  whether a pattern names a reference. *Asked*: `parse(text)`, `names(reference)`, `find(references)`.
- **Code**: one file as the linter reads its language, test code left out. *Holds*: its Path, its Language or none,
  its Declarations, Nodes and References; a file in no language has none of them. *Alone*: "every one there is".
  *Asked*: `declarations(kinds) → Declarations | Refusal`.

### `manifest`: what a package depends on

- **Version**: what a dependency asks for, one of `unsaid`, `unknown`, or `written(text)` (`^1.2`).
- **Need**: why a dependency is needed, one of `unsaid`, `use`, `build`, `peer`, or `development`.
- **Source**: where a dependency comes from, one of `registry`, `project`, `workspace`, `directory(path)`,
  `address(text)`, `inherited(name)`, or `unknown`.
- **Dependency**: one package a manifest depends on. *Holds*: the package's name, Version, Need, whether optional,
  Source, and Line. *Asked*: `published` (from the registry and no peer).
- **Dependencies**: a list of dependencies. *Asked*: `published`, `of_package(name)`.
- **Offer**: a dependency a workspace around a manifest offers to inherit. *Holds*: the Dependency and the
  workspace's Path.
- **Offers**: a list of offers. *Asked*: `named(name)`.
- **Manifest** (entity, id = its path): a file that says what a package depends on. *Holds*: the Dependencies it
  states (direct ones only), its `replacements` (Dependencies it, or a workspace written in it, puts in place of
  others), and its Offers.

### `file`: what any path is

- **Instance**: an instance of a layer that a path is in. *Holds*: the Layer (full), the instance's Path, and its
  Generality or none.
- **Instances**: a path's instances, the outermost first. *Asked*: `innermost`, `in_layer(layer)`.
- **Package**: the package a path is in. *Holds*: the Path of the manifest that holds the path, and whether that
  manifest says, of every dependency, the name code uses for it.
- **Content**: what a path reads as, one of `Text(text)`, `Binary` (a file that is not text), `Directory`, or
  `Absent`.
- **File** (entity, id = its path): what is at one path of the repository, a directory being a file as Unix has it.
  *Holds*: whether it is there (an ignored path is), its Language or none, its Instances, and its Package or none.
  *Alone*: unit and together. *Asked*: `unit`, `together(other)`.

### `linter`: the other end

- **Request**: what the linter asks of the rule, one of `Describe` or `Check(directive, place, root)`.
- **Question**: what the rule asks of the linter, one of `File(path)`, `Code(path)`, `Manifest(path)`,
  `Content(path)`, `Languages`, or `Run(command)`.
- **Linter**: the linter as the rule reaches it, over standard input and output, one JSON line per message. *Alone*:
  carrying messages; it keeps nothing. *Asked*: `receive() → Request`, `ask(question) → its answer`,
  `reply(description or Refusal)`, `reply(verdict)`.

### `repository`: what the rule reaches

- **Repository**: the repository as the rule reads it, by path, for the whole run. *Alone*: asking again costs
  nothing and gives the same answer. *Asked*: `file(path)`, `code(path)`, `manifest(path)`, `content(path) → Content
  | Refusal`, `languages`.
- **Programs**: the programs the spec lets the rule run, run by the linter. *Holds*: the Linter and the Root.
  *Asked*: `run(command) → Exit | Refusal`.

### `rule`: one rule program

- **Rule**: a program that checks one line of the spec on one place. *Holds*: its source and its check,
  `check(directive, place, repository, programs) → Verdict`. *Asked*: `description → text | Refusal`,
  `serve(linter)`.

## 2. How the smaller make the larger

```
Rule ─ check, serve
├─ Linter ─ Request ─ Directive ─ (Directive…);  Place ─ Layer, Paths, Listing ─ Paths ─ Path;  Root
│          Question ─ Path, Command
├─ Repository ─ Linter
│   ├─ File ─ Language, Unit, Instances ─ Instance ─ Layer, Path, Generality;  Package ─ Path
│   ├─ Code ─ Language ─ Kinds ─ Kind
│   │   ├─ Declarations ─ Declaration ─ Kind, Span, Signature ─ Params ─ Param ─ Type ─ Kind, Symbol;  Return ─ Type
│   │   ├─ Nodes ─ Node ─ Shape, Span
│   │   └─ References ─ Reference ─ Line, Path, Target ─ Paths;  Origins ─ Origin ─ Target
│   ├─ Manifest ─ Dependencies ─ Dependency ─ Version, Need, Source, Line;  Offers ─ Offer ─ Dependency, Path
│   ├─ Content
│   └─ Languages ─ Language
├─ Programs ─ Linter, Root;  Exit ─ Command ─ Path;  Root
└─ Verdict ─ Findings ─ Finding ─ Location ─ Path, Line;  Refusal
Filter ─ Glob, Listing, Selection ─ Paths, Findings        Pattern ─ Reference
```

## 3. The order

| Layer | Module | Concepts | Uses |
|---|---|---|---|
| 1 | `path` | Path, Paths, Line, Span, Glob, Unit, Root | — |
| 2 | `verdict` | Refusal, Location, Finding, Findings, Verdict | 1 |
| 3 | `spec` | Layer, Generality, Kind, Kinds, Directive, Listing, Filter, Selection, Place | 1, 2 |
| 3 | `program` | Command, Exit | 1, 2 |
| 4 | `code` | Language(s), Symbol, Type, Param, Return, Signature, Declaration(s), Shape, Node(s), Target, Origin, Reference(s), Pattern, Code | 1–3 |
| 4 | `manifest` | Version, Need, Source, Dependency(ies), Offer(s), Manifest | 1 |
| 5 | `file` | Instance(s), Package, Content, File | 1, 3, 4 |
| 6 | `linter` | Request, Question, Linter | 1–5 |
| 7 | `repository` | Repository, Programs | 1–6 |
| 8 | `rule` | Rule | all |

Each module uses only the layers below it. The two modules at layer 3 do not use each other, and neither do the two
at layer 4. Inside a module, each concept needs only those before it in this list:

- `path`: Paths → Path, Glob. Span → Line. Glob → Path. Unit → Path. Root → Path.
- `verdict`: Location → Path, Line. Finding → Location, Path. Findings → Finding. Verdict → Findings, Refusal.
- `spec`: Layer, Generality, Kind → nothing. Kinds → Kind, Refusal. Directive → Refusal. Listing → Paths.
  Filter → Glob, Listing, Selection, Finding. Selection → Paths, Findings. Place → Layer, Paths, Listing.
- `program`: Command → Path. Exit → Command, Root, Finding.
- `code`: Language → Kinds. Languages → Language, Kinds, Place, Refusal. Symbol → Path. Type → Kind, Symbol.
  Param → Type. Return → Type. Signature → Param, Return. Declaration → Kind, Path, Span, Signature, Type.
  Declarations → Declaration, Kinds. Shape → nothing. Node → Shape, Span. Nodes → Node. Target → Path, Paths.
  Origin → Target. Reference → Line, Path, Target, Origin. References → Reference. Pattern → Reference.
  Code → Path, Language, Declarations, Nodes, References, Kinds, Refusal.
- `manifest`: Version, Need → nothing. Source → Path. Dependency → Version, Need, Source, Line. Dependencies →
  Dependency. Offer → Dependency, Path. Offers → Offer. Manifest → Path, Dependencies, Offers.
- `file`: Instance → Layer, Path, Generality. Instances → Instance, Layer. Package → Path. Content → nothing.
  File → Path, Unit, Language, Instances, Package.
- `linter`: Request → Directive, Place, Root. Question → Path, Command. Linter → Request, Question, File, Code,
  Manifest, Content, Languages, Verdict.
- `repository`: Repository → Linter, File, Code, Manifest, Content, Languages, Refusal. Programs → Linter, Root,
  Command, Exit, Refusal.
- `rule`: Rule → Linter, Request, Directive, Place, Repository, Programs, Verdict, Refusal.

There are three places where a circle would have come in, and how each is avoided:
- A Pattern names a Reference, so a References list that searched by pattern would loop back. The search belongs to
  Pattern: `pattern.find(references)`.
- The Linter decodes Files and Codes, and Repository is built on the Linter. So the Linter only carries messages and
  keeps nothing; keeping answers is the Repository's, one layer up.
- An Exit turns printed text into a Path. Root does that, at the bottom, so Exit does not need Programs or
  Repository.

No flow is a fixpoint. The only recursion is `Directive.unread`, which walks the directives inside a directive. It
ends because lines nest only finitely deep.

## 4. Main flows

```
rule.serve(linter):                                   -- one request per run; the process ends after its reply
  case linter.receive()
    Describe → linter.reply(rule.description)
    Check(directive, place, root) →
      verdict ← rule.check(directive, place, Repository(linter), Programs(linter, root))
      if verdict is a Refusal            → linter.reply(verdict)          -- told as it is
      else if directive.unread() is r    → linter.reply(r)                -- `cycles` has no property `max`
      else                               → linter.reply(verdict)

rule.description:
  if rule.source begins with `//!` lines → those lines, each without `//!` and one space, joined by spaces
  else                                   → Refusal("the rule does not say what it is")

directive.unread():                                   -- the first unread item, in written order
  for a in directive.arguments not read    → Refusal("`<name>` takes no argument `<a>`")
  for p in directive.properties not read   → Refusal("`<name>` has no property `<p>`")
  for l in directive.lines:
    if l was not read                      → Refusal("`<name>` has no line `<l.name>`")
    if l.unread() is r                     → r
  none

kinds ← Kinds.parse(text):
  for word in text split by "|", trimmed:
    if Kind table has no word → Refusal("`<word>` is no kind: <every Kind, joined by ', '>")
  Kinds(the words, as written)

languages.admit(kinds, place):
  if place.code.paths is empty → none
  for kind in kinds.each: if not languages.has(kind) → Refusal("no language here has a `<kind>`")
  none

code.declarations(kinds):
  if code.language is none → empty Declarations                    -- a file in no language says each
  for kind in kinds.each:
    if not code.language.says_each(kind)
      → Refusal("the language of <code.path> does not say each <kind> there is: give a `path`")
  code.declarations.of_kinds(kinds)

filter.select(listing):
  if filter is no filter → Selection(listing.paths, no findings)
  for written in filter's globs:
    case Glob.parse(written)
      why          → findings add Finding.no_path(written, why)       -- `[a` is no path: …; empty is "empty"
      glob         →
        if listing.paths.matching(glob) is empty
          hint ← if not glob.has_slash and listing.paths.matching(glob.anywhere()) is not empty
                   then "`**/<glob>` is in every directory" else "fix the path, or remove it"
          findings add Finding.nowhere(written, listing.noun, hint)  -- no code is in `lib.rs`
        else taken add listing.paths.matching(glob)
  Selection(taken, in listing order, each once; findings)

file.unit:
  if file.language is some and file.language.namespace → Unit(file.path.parent)   -- `.` at the root
  else                                                 → Unit(file.path)

file.together(other):                                 -- "none" equals "none" on both sides
  file.instances.innermost = other.instances.innermost   (same Layer and Path)
  and file.package.manifest = other.package.manifest

reference.is_own:   reference.prefixes.count = 1 and reference.target.in_project
reference.packages: reference.target.package, then each origin.target.package; each once, in that order
reference.files:    reference.target.files
reference.said:     "`<text>`", then ", which is " and each origin's "`<text>`" joined by " or ", when it has origins

pattern.names(reference):
  if reference.is_own → no                            -- an `exec` declared here is not the `exec` denied
  for a in the pattern's alternatives:
    if a matches a prefix of reference, unless a ends in `*` and reference.target.in_project → yes
    if a matches reference.target.package                                                       → yes
    for origin in reference.origins:                  -- taken as from outside
      if a matches origin.text or a matches origin.target.package                               → yes
  no

pattern.find(references): the references the pattern names, in order

dependency.published: dependency.source is registry and dependency.need is not peer

repository.content(path):
  ask linter Content(path), once per path in the run
  unreadable → Refusal("cannot read `<path>`")        -- not there is Absent, not a refusal
  else       → the Content

root.locate(printed, ran_in):
  relative                          → ran_in.join(printed)       -- src/main.rs in apps/linter
  absolute and inside the repository → printed without the root
  else                              → Path(printed), as printed

programs.run(command):
  case linter.ask(Run(command))
    did not run, why        → Refusal(why)            -- which runs are allowed is the linter's
    status, printed, complained → Exit(command, status, printed, complained, programs.root)

exit.failure():
  head  ← first 20 lines of exit.complained, or of exit.printed when nothing was complained of
  ended ← "ended with status <n>:" or, with no status, "was ended by a signal:"
  Finding.at(At(command.directory, none), "`<command.text>` <ended>\n<head>", none)
```

Three rules, to show each step asks the thing that knows:

```
count declarations:
  kinds ← Kinds.parse(directive.property("kind"))?
  repository.languages.admit(kinds, place)?
  selection ← Filter.parse(directive.argument(0)).select(place.code);  findings add selection.findings
  for path in selection.paths: for d in repository.code(path).declarations(kinds)?: …

uses (asks outside its place):
  allowed ← the Layers the directive names
  for path in place.code.paths, for ref in repository.code(path).references, for target in ref.files:
    for instance in repository.file(target).instances:
      if no allowed layer contains instance.layer → findings add Finding.at(At(path, ref.line), …ref.said…, none)

formatted:
  for dir in place.instances:
    exit ← programs.run(Command(the check program, its arguments, dir))?    -- prints each file it would change
    if exit.failed:
      changed ← exit.locate(line) for each line exit printed that is not empty
      if changed is empty → findings add exit.failure()
      else for path in changed → findings add Finding.unformatted(path, the fixing command's text)
```

## 5. Where cases differ

- **Rules.** Every rule has a source that begins with its comment, and a check with one signature. `serve` belongs
  to Rule, the same for all of them. A rule differs only in the body of its check. To add one, write a new program:
  nothing else changes.
- **Languages** are data, not code. A Language holds its kinds, the kinds it says each of, and whether a directory
  is one namespace. A new language is one more Language sent by the linter, and the SDK stays the same.
- **Closed choices**: where a name leads (Target), what a declaration is typed with (Signature), where a dependency
  comes from (Source), its Version and Need, how a path reads (Content), where a finding is (Location), what a rule
  answers (Verdict), which of the place's files (a Listing's sort), and the Request and Question on the wire. Each
  case holds only what it needs, so a state that cannot happen cannot be written. What all cases are asked is
  answered by the choice itself. Adding a case touches only that choice.
- **Shared wordings** are constructors of Finding in one place. A rule never spells them itself. A new shared
  wording is one more constructor.
- **Kinds** and **Shapes** are each a closed table written as a spec writes them. A new kind is one more row, and
  "no kind" lists the rows.

## Decided

- A spec line is a **Directive**, and **Line** means a line number, so the one word has one meaning.
- "What a written name means" is the file that declares it. "What it stands for" is an **Origin**. "Where it
  leads" is a **Target**.
- The place's files are three **Listings**, each knowing its noun, so the path-filter wording never asks the rule
  what it filtered.
- A Declaration's parameters, return and type live in one **Signature**: `Callable` for function and method,
  `Typed` for field, `Untyped` for every other kind, since nothing else has them.
- A path printed outside the repository is kept, as printed, in a Path. The language's completeness and its kinds
  belong to **Language**, which the linter sends.
- The linter answers every question. A question it cannot answer is its own failure, which the rule never sees. The
  two answers that are the rule's to pass on are a content that cannot be read (``cannot read `a.bin` ``) and a run
  that did not happen (the linter's why).
- A run serves one request, `Describe` or `Check`, then ends.
- What was left unread is refused by naming the first unread item in written order: arguments, then properties,
  then the lines inside, depth first. The wordings are `` `x` takes no argument `a` ``, `` `x` has no property
  `p` `` and `` `x` has no line `l` ``.
- Kinds refuse the first word that is no kind; `admit` refuses the first kind, in written order, that no language
  has; `declarations` refuses the first kind, in written order, the file's language does not say each of.
- An empty glob between two `|` is reported with `no_path` ("is no path: empty"). Name patterns are trimmed like
  path globs. An alternative ending in `*` speaks for all of something. An Origin is matched on its whole text and
  on its package: the linter gives no parts for it.
- A source that does not begin with `//!` is answered with the refusal "the rule does not say what it is". The
  description is the `//!` lines, each with the marker and one space removed, joined by spaces.
- A failed run's finding is its first line, `` `<command>` ended with status <n>: `` or `` `<command>` was ended by
  a signal: ``, then the 20 lines on lines of their own.
- Left out, because no rule asks for them: the modules around a declaration, a member's type as text, the path a
  name is written in, the name code uses for a dependency or whether it is renamed, and which library a name leads
  into. Left to the linter: sorting findings and telling each once, exceptions, line numbers, which programs a rule
  may run and in which directories, and telling of an allowed program never run.
