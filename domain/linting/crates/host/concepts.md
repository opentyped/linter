# The host's concepts

The host lays the spec's layers over the repository, runs each check's rule as a guest in a sandbox, and judges what
the guests found into one report.

## 1. The concepts

**From outside**, used as given and never changed: the `Graph` (its files sorted by path, each with its language,
whether it is a test, its parse stop and its comments, each a `graph::Comment` with the lines it is about; the declarations, syntax
and names of the code, each declaration saying whether it is a test; packages, manifests and workspaces; the files
arch.spec ignores; its languages, those of the spec in the spec's order), the `Spec` (`Layer`s, asked through `Layers`:
`place`, `overlaps`, `vacancies`, `inside`; `Rule`, with the `rule::Permission`s it has to run commands; `rule::Check`, with
its `layer::Chain` of layer names, setting and `except`s; languages; `ignore` and `tests` globs; each with its line),
`Path`, `layer::Files`, `layer::Instance` (a place in a layer) and `Target` (where a name leads). The host's own, made
by who calls it: `Repository` (its root, spec, graph, and the files Git does not track yet) and `Trust` (`Programs` or
`Nothing`), which `lets(rule)` be asked when programs may run or the rule runs none.

### Values

- **Line** (`position::Line`, the generic package's): a line of a file, counted from 1. *Answers for* the absence of a line: it is `None`,
  which comes before line 1. It is shown as 0 only where a finding is printed or sent. It holds what
  a rule says as the rule says it: the sdk's line is a number too, and a rule's 0 is kept, not made `None`.
- **Finding** (`finding.rs`): one thing wrong. It holds a path, a line, the rule, what is wrong, how to fix it,
  the line of arch.spec that asked, and whether it is firm: nothing lets it off, as its rule said. *Answers for* its own order: by path, then line, then the rest, so that two
  equal findings are one. Made by `new(rule, path, line, message).hint(h)`, `of_spec(line, message)` (rule `spec`,
  path arch.spec, at that line) and `placed(found, check)`: what a guest sent, with no path made `.`, one of
  arch.spec put at the check's line, and the check's line as its spec line. A message and a hint are any text, as
  the sdk's `Finding` takes them. Sent with its spec line as a number, 0 for none: `Serialize` is written out, as a
  derive would need a function of `&Option<Line>`, which the lints refuse.
- **Request** (`contract.rs`, the record of `rule.wit` generated there, and made there): what one check covers,
  given to its rule before it asks anything: the check's setting as JSON; the names of its layer and those around it,
  outermost first (none at the top); the layers beside it and inside each, and the layers inside it, at any depth, as
  paths (all of them at the top, for both); the instances of its layer that hold a file (`""`, the root, at the top);
  its files; of those, the code, in a language and not tests; and those Git does not track.
- **Verdict** (`verdict.rs`, the sdk's word): what a check's rule gave back for its request: what it found, as the
  rule says it, and the permissions that let a command it asked for.
- **Program** (`process/program.rs`): what a command runs: the system's, by its name, or a file of the repository,
  found from the directory it runs in.
- **Refusal** (`process/refusal.rs`): why a command is not run, said to the rule.
- **Rejection** (`module.rs`, beside the `Module` it refuses): why a module is not run.
- **Fault** (`judge/fault.rs`): something wrong that the host tells itself. *Asked*: `finding()`, the one place where
  each kind says what is wrong, where, and how to fix it.

### Entities and lists

- **Places** (`places.rs`, given to the commands too): where each of the graph's files is in the spec's layers: each
  file as layers see it, and its `Instance`s, outermost first, by the file's number in the graph (graph numbers its
  files with a `u32`, and the places take its numbers). *Asked*: `of(at)`, `place(spec, graph, path)` for any path
  (a path that is no file is placed as written), `file(graph, path)` (a file of the graph as layers see it), `iter()` (each file's, in the graph's order, as `&Places` gives
  them too) and `files()` (the files as layers see them, for overlaps and vacancies). It is the one place files are
  placed: a file is placed as `locate(file)`, its own, gives it: one with the directory of its stem when its language
  `joins` them (`wallet.rs` is `wallet`), else itself.
- **Files**, **Code**, **Packages** (`guest/`), **Process** (`process.rs`): what a rule may ask, each answering the
  interface of `rule.wit` it is named for. Files and Code ask the repository and its places, Packages the
  repository. Test code is left out of what Code tells, and needs that are only indirect out of what Packages tells.
  What is absent has an empty answer, never an error. The Process holds the root, the rule's permissions and those
  it has used; it *answers for* running only what the spec lets, only inside the repository. *Asked*: `run`,
  `used()`.
- **Guest** (`guest.rs`): a rule's module running for one check, in its sandbox. It reads the repository's files, its
  error stream reaches the person, and it reaches nothing else. Its questions are answered by its Files, Code,
  Packages and Process.
- **Module** (`module.rs`): a rule's module, as the lock has it, linked and ready, with what the rule's line of
  arch.spec lets it run. *Asked*: `check(repository, places, request) -> Verdict`.
- **ModuleMap** (`modules.rs`): the module of each rule, by the rule's name; loaded by who calls the host.
- **Allow** (`judge/allow.rs`): a `linter:allow` comment of a file, as it lets findings off: the rules it names, why,
  its **Reach** (`File`, or the `Lines` the comment is about), and the rules that have let one off. Read by
  `read(file, comment)` where the comment is one. *Asked*: `fault(rules) -> Fault?` (what is wrong with its form),
  `let_off(finding)`, `idle(unasked) -> Fault?`.
- **Allows** (`judge/allows.rs`): those of the graph's files that are well formed, in the order of their files and
  lines. *Asked*: `let_off(finding)`, by the first that does; `idle(unasked)`.
- **Excepts** (`judge/excepts.rs`): one check's `except` globs, with the paths of the findings they let stand.
  *Asked*: `let_stand(finding)`, `idle()`.
- **Report** (`report.rs`): everything one run says: the findings to fix; the accepted ones, left empty for who keeps
  them (sent as `known`); those let stand by a comment or an except (`excepted`); the rules not asked. *Asked*:
  `narrow(paths)`, `all()`.

### Processes

- `lint(repository, modules, trust) -> Report | error` (`lint.rs`), which asks each check (`ask`).
- `judge(repository, places, verdicts, unasked) -> Report` (`judge.rs`).
- `describe(engine, wasm) -> String | error` (`module.rs`): what a module says of itself.

## 2. How the smaller make the larger

```
Report ── Finding ── Line
lint
├── judge
│   ├── Allows ── Allow ── Fault, Finding
│   ├── Excepts ── Fault, Finding
│   └── Fault ── Finding, Line, Verdict, Places
├── Verdict  (one per check that ran, from its Module)
│   ModuleMap ── Module ── Guest, Rejection, Verdict
│                          Guest
│                          ├── Files ──── Places
│                          ├── Code ───── Places
│                          ├── Packages
│                          └── Process ── Program, Refusal
└── Request ── Places
```

## 3. The order

Each concept needs only those of a lower layer.

| Layer | Concepts | Needs | Module |
|---|---|---|---|
| 0 | Repository, Trust, and what is given | nothing here | `repository`, `trust` |
| 1 | Places, Program, Refusal, Rejection, rule.wit's types | the outside | `places`, `process`, `module`, `contract` |
| 2 | Request, Verdict, Finding, Process, Files, Code, Packages | Places; rule.wit's; Line; Program, Refusal; Places; Places; — | `contract`, `verdict`, `finding`, `process`, `guest` |
| 3 | Guest, Fault, Report | Files, Code, Packages, Process; Finding, Line, Verdict, Places; Finding | `guest`, `judge`, `report` |
| 4 | Module, Allow, Excepts | Guest, Rejection, Verdict, Request; Fault, Finding; Fault, Finding | `module`, `judge` |
| 5 | ModuleMap, `describe`, Allows | Module; Rejection; Allow, Fault | `modules`, `module`, `judge` |
| 6 | `judge` | Allow, Allows, Excepts, Fault, Report, Verdict, Places | `judge` |
| 7 | `lint` | ModuleMap, Request, Places, `judge`, Report | `lint` |

`locate` is of `places`, and asks only the file's language.

The modules need each other one way only: `places` needs only the outside; `contract` needs `places` and
`repository`, for the request it builds; `verdict`, `finding` and `process` need `contract`; `guest` needs
`contract`, `places`, `process` and `repository`; `module` needs `contract`, `guest`, `places`, `repository` and
`verdict`; `modules` needs `module`; `report` needs `finding`; `judge` needs `finding`, `places`, `report`,
`repository` and `verdict`; `lint` needs all of them. There is no circle between modules, and none between concepts,
since every need points to a lower layer. Below `src` a crate has one directory, and a file a name of one word: the
request lies under the contract whose record it builds, the program and refusal under the process that alone uses
them, and the line under the finding that points at it; the map of modules is `modules.rs`, beside `module.rs`.

Four places looked as if they might need each other:

- Guest and Process: the process answers the `process` interface of `rule.wit`, so it needs the contract. It lies
  below both, in `contract.rs`; the guest holds the process, and the process knows no guest.
- Places and Fault: overlaps and empty layer paths are faults, but the places only place files. A `Fault` asks the
  spec's `Layers` of the places' files itself.
- Code and Places: `Code` reduces `Several` by asking `places.of(file)` for the innermost place. The places ask
  nothing of code.
- Module and Guest: a module is linked to the guest's interfaces and runs one; the guest knows nothing of modules. The
  permissions a check used travel out in its `Verdict`, so no state is shared between checks.

## 4. The main flows

```
lint(repository, modules, trust):
  places = Places(spec, graph)
  asked, unasked = spec.rules parted by trust.lets(rule)
  checks = spec.checks whose rule is asked
  verdicts = for each of checks, at once: ask(check)
  if one failed: the first in spec order, "arch.spec:{line}: {rule}: {cause}"   -- all are collected first
  judge(repository, places, the (check, verdict) of those that ran, the names of unasked)

ask(check):
  module = modules[check.rule]                                 else fail: "its module is not loaded"
  request = Request(check, repository, places)
  if request.files is empty: none
  module.check(repository, places, request)                    -- a Guest in a Store, asked `check`

judge(repository, places, verdicts, unasked):
  own = parse_stops, overlaps, empty_layer_paths, unused_globs, unused_languages, unused_rules,
        unused_permissions(verdicts), excepted_code_files              -- of the spec, the graph and the verdicts
  for each comment of each file that Allow.read reads: its fault(spec.rules) into faults, else it into allows
  for each (check, verdict) of verdicts, in spec order:
    excepts = Excepts(check)
    for each found of verdict: finding = Finding.placed(found, check)
      if not found.firm and (allows.let_off(finding) or excepts.let_stand(finding)):
        excepted += finding                                           -- comments first
      else findings += finding
    faults += excepts.idle()
  faults += allows.idle(unasked)
  findings += each fault.finding() of faults and own                  -- none of them is let off
  sort findings; equal ones are one

Request(check, repository, places):
  chain = check.chain; depth = its length (0 at the top); outer = chain without its last
  layers = chain's names; beside = spec.layers.inside(outer); within = spec.layers.inside(chain)
  for each file of graph, beside its instances in places:
    if the first `depth` instances are of the chain's layers:
      instance = instances[depth - 1].path, "" at the top: once in instances
      files += file; untracked += file when Git does not track it; sources += file when in a language and no test

Places(spec, graph): for each file, spec.layers.place(locate(file))
locate(file): Stem(path) when file's language joins a file with the directory of its stem, else Plain(path)
places.place(spec, graph, path): places.of(path's number) for a file of graph; else spec.layers.place(Plain(path))

Files, asked by a rule:
  is_known(p) = p is a file in a language;           exists(p) = p is a file, or one arch.spec ignores
  unit(p) = p's directory ("." at the root) when p's language makes all files of a directory one module, else p
  stem(p) = places.file(graph, p)'s stem: p less its ending, of a Stem; nothing of a Plain file or another path
  instances(p) = places.place(spec, graph, p)

Code, asked by a rule:
  declarations(file), members(declaration): the declarations that are no test, with the graph's numbers
  pieces(file): the syntax that is in no test declaration, numbered again, parents mapped to the new numbers
  references(file): the names that are in no test code; each Several(files) target keeps the first file of
                    each innermost instance a file of it is in, and the first file that is in none
  tells(file, kind) = file in no language, or its language tells every `kind`
  is_spoken(kind)  = some language of the graph has `kind`

Packages, asked by a rule:
  packaged(file)          = its package's manifest, and whether its dependencies say the names code calls them by
  dependencies(manifest)  = its needs, but those only indirect
  replacements(path)      = what the package or workspaces with that manifest take instead
  offered(manifest)       = what the workspaces it inherits from offer, by workspace
  -- a package is found by its manifest as graph's packages give it: `get_by_path`, one or none

Process.run(program, args, directory):
  permission = the first of the rule's that lets program and args            else Refused(NotLet)
  used += permission                                    -- a permission is used once asked, run or not
  dir = root/directory, when directory goes down only ("" is the root)       else Refused(Outside(directory))
  when program has a "/": it goes down only                                  else Refused(Outside(program))
                          Program.find(program, dir, root)                   else Refused(NotFound)
  else: Program.System(program)
  run it with args in dir: status (-1 when a signal ended it), output and errors as text, bytes that are no text
  replaced                                                                    else Refused(NotStarted)

Module.load(engine, rule, wasm):
  a component of wasm                                   else fail: Rejection NotAComponent, then the cause
  linked to WASI and the guest's interfaces             else fail: Rejection OtherVersion
  with rule's permissions as what it may run

describe(engine, wasm):
  instantiate wasm with every import a trap, and ask `about`   else fail: "is not a rule: {cause}"

Allow.read(file, comment):
  after its marks, the comment's first line starts `linter:allow`, its word ending there (`-file`, a comma, a space,
  `--` or nothing follows); then rules parted by commas or spaces, then `--` and why; with `-file` its reach is the
  File, else the lines the comment is about
Allow.fault(rules):
  naming no rule: AllowWithoutRule; else naming one rules has not: AllowUnknownRule (the first);
  else saying no why: AllowWithoutReason; else none
Allow.let_off(finding):
  when finding is in its file, on its lines (with -file, every line and none), of a rule it names: that rule is
  marked as reached, and the finding is let off
Allow.idle(unasked): the first rule it names that it never reached and that is not unasked: AllowLetsOffNothing

Excepts.let_stand(finding): when a glob of the check's excepts matches finding.path: covered += path
Excepts.idle(): each glob matching none of covered: UnusedGlob, at its except's line

Report.narrow(paths):
  no paths: all stay; else, with "." read as the root, in findings, accepted and excepted a finding stays when
  it is of arch.spec, or its path is inside one asked, or holds one
```

## 5. Where the cases differ

- **Target**: `File`, `Several(files)`, `External(name)`, `Library(name)` or `Unknown`. `Several` alone is reduced,
  and it stays `Several` however many files are left. A new kind is one more case, given to rules as it is.
- **A check**: it ran, giving a `Verdict`; it did not run, as its layer has no file (`None`); or it failed. A check of a
  rule not asked is not run at all.
- **Program**: `Repository(name, file)`, when the name has a `/`: looked for on disk in the directory, then each one
  above it to the root (`node_modules/.bin/eslint` asked in `web/app` is `web/node_modules/.bin/eslint`).
  `System(name)`, when it has none: what the system runs by that name. The process tells the two apart, once.
- **Refusal**, answered to the guest, which decides what to do: `NotLet` ("the spec does not let this rule run
  `{words}`"), `Outside` ("`{path}` is not in the repository"), `NotFound` ("there is no `{program}` in or above the
  directory") and `NotStarted` ("running `{program}`: {error}"), when the process let it and it did not start.
- **Rejection**: `NotAComponent` ("loading rule `{rule}`", before what the runtime said), `OtherVersion` ("rule
  `{rule}` was built for another version of the linter: `linter upgrade` takes this one's, and one of your own has to
  be built again") and `NotARule` ("is not a rule"), the one `describe` gives.
- **Fault**, the host's own findings: each kind is made by its owner, and turned into a finding in one match, never
  let off. On arch.spec its rule is `spec` and its spec line its line; in a file its spec line is none.

  | Kind | Owner | Rule, path | Line | What is wrong | How to fix |
  |---|---|---|---|---|---|
  | ParseStop | Graph | `parse`, the file | the stop; none when none of it parses | does not parse from here: that part is not checked | fix it, or `ignore` it in arch.spec |
  | Overlap | the spec's layers | `spec` | the later layer's | `` `{first}` and `{later}` both have {file} `` and ` and {n} more` when there are | give each layer paths of its own |
  | EmptyLayerPath | the spec's layers | `spec` | the layer's | nothing of `{layer}` is at `{path}` | fix its path, or remove it |
  | UnusedGlob | the spec and graph; Excepts | `spec` | the glob's line | `{glob}` covers nothing | remove it |
  | UnusedLanguage | the spec and graph | `spec` | the language's | no file is in `{name}` | remove it: it can come back with one |
  | UnusedRule | the spec | `spec` | the rule's | nothing is checked with `{rule}` | use it, or remove it |
  | UnusedPermission | the verdicts | `spec` | the rule's | lets `{rule}` run `{command}`, which it does not | remove it |
  | ExceptNamesCodeFile | the spec and graph | `spec` | the except's | excepts {file}, which can say so itself | a comment there: linter:allow <rule> -- <why> |
  | AllowWithoutRule | Allow | `allow`, the file | the comment's | names no rule | linter:allow <rule> -- <why>, or remove it |
  | AllowUnknownRule | Allow | `allow`, the file | the comment's | names `{rule}`, which is no rule of arch.spec | the same |
  | AllowWithoutReason | Allow | `allow`, the file | the comment's | does not say why | the same |
  | AllowLetsOffNothing | Allow | `allow`, the file | the comment's | lets `{rule}` off, which finds nothing here | the same |

  An `ignore` glob covers nothing when it matches no file arch.spec ignores, a `tests` glob when it matches no file
  read, and an except's when it matches no finding its check let stand. One more fault is one more kind with its owner
  and its arm in `finding`, and the others do not change.

## Decided

- Permissions are judged per rule, over all its checks that ran, and the finding goes on the rule's line. Of the
  permissions that let a command, the first is the one used.
- Comments let findings off before excepts. An except that covers only findings a comment already lets off covers
  nothing, and is told.
- A comment lets a rule off where it finds nothing when it let no finding of that rule off itself: a finding an
  earlier comment let off does not count for a later one. Only rules that were not asked are spared this.
- An except that covers nothing is told only of a check that ran; one that names a code file is told of every check.
  A code file is a file in a language, tests among them, since any such file can carry a comment.
- The rules not asked are every rule of the spec that runs programs, when programs may not run, whether a check uses
  it or not.
- Checks run at once, and all of them are awaited; the first failure in spec order is the one told. A rejected module
  fails before any check runs, when the modules are loaded.
- `describe` asks a module only what it says of itself; it does not reject one built for another version, as loading
  it for a check does.
- Declarations keep the graph's numbers; pieces are numbered again. Test code in a source file is what lies in a
  declaration the graph calls a test; a name outside it that reaches a test declaration still names it.
- `Several` reduced to one file stays `Several`: it still says that several files write it together.
- A need that is only indirect is left out of a manifest's needs.
- Ignored files are out of the places, the requests, the parse faults and the comments judged; an ignored file still
  exists, and is placed as written.
- At the top, the layers beside and the layers inside are both every layer of the spec, at any depth.
- "Any language here" is any language of the graph, which has the spec's.
- A program is looked for on disk, not among the files as read: a program is often a file the reading leaves out.
- Every rule of the spec has its module, as the caller loads them from the spec; a check whose rule has none fails.
- The host's own findings are of the rules `parse`, `allow` and `spec`, which arch.accepted names too.
- What a module says of itself is asked by `describe`, as the host describes a rule with it; `about` is the word of
  `rule.wit`'s export, a preposition, and stays there.
- `Request` is a record of `rule.wit`, declared where it is generated; what one check covers is the host's own work,
  and is written in `contract.rs` all the same, where the macro declares the record: a type is read whole there.
- The words are those of the field each part is of: what a rule gives back is its `Verdict`, as the sdk says; the
  types of `rule.wit` are the `contract`, as a pack's are in packaging's `contract.rs`; where the files are in the layers are
  their `Places`; the process a rule runs commands through is a module of its own, with its program and refusal; a
  finding has its own module, with the line it points at. The crate keeps the name `host`, the runtime's word.
- Paths arrive relative to the root. The root is `.` where a finding or a narrowing names it, and `""` where a
  directory is asked; `.` as a directory goes nowhere down, and is refused.
