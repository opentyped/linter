# The host's concepts

The host lays the spec's layers over the repository, runs each check's rule as a guest in a sandbox, and judges what
the guests found into one report.

## 1. The concepts

**From outside**, used as given and never changed: the `Graph` (its files sorted by path, each with its language,
whether it is a test, its parse stop and its `linter:allow` comments, as `Allow`; the declarations, syntax and names
of the code, each declaration saying whether it is a test; packages, manifests and workspaces; the files arch.spec
ignores; its languages, those of the spec in the spec's order), the `Spec` (`Layer`s, asked through `Layers`:
`place`, `overlaps`, `unmatched`, `inside`; `Rule`, with the `Command`s it may run; `Check`, with its `Chain` of
layer names, config and `Except`s; languages; `ignore` and `tests` globs; each with its line), `Path`, `Patterns`,
`Place` and `Target` (where a name leads). The host's own, made by who calls it: `Repository` (its root, spec, graph,
and the files Git does not track yet) and `Trust` (`Programs` or `Nothing`), which `lets(rule)` be asked when
programs may run or the rule runs none.

### Values

- **Line** (`report/line.rs`): a line of a file, counted from 1. *Answers for* the absence of a line: it is `None`,
  which comes before line 1. It is shown as 0 only where a finding is printed or sent (`Line::number`).
- **Finding** (`report/finding.rs`): one thing wrong. It holds a path, a line, the rule, what is wrong, how to fix it
  and the line of arch.spec that asked. *Answers for* its own order: by path, then line, then the rest, so that two
  equal findings are one. Made by `new(rule, path, line, message).hint(h)`, `of_spec(line, message)` (rule `spec`,
  path arch.spec, at that line) and `placed(found, check)`: what a guest sent, with no path made `.`, one of
  arch.spec put at the check's line, and the check's line as its spec line.
- **Request** (made in `bindings.rs`, a record of `rule.wit`): what one check covers, given to its rule before it asks
  anything: the check's config as JSON; the names of its layer and those around it, outermost first (none at the top);
  the layers beside it and inside each, and the layers inside it, at any depth, as paths (all of them at the top, for
  both); the instances of its layer that hold a file (`""`, the root, at the top); its files; of those, the code, in a
  language and not tests; and those Git does not track.
- **Run** (`guest/run.rs`): what a check's rule gave back when it ran: what it found, as the rule says it, and the
  permissions that let a command it asked for.
- **Program** (`shell/program.rs`): what a command runs, found from the directory it runs in.
- **Refusal** (`shell/refusal.rs`): why a command is not run, said to the rule.
- **Rejection** (`guest/rejection.rs`): why a module is not run.
- **Fault** (`report/fault.rs`): something wrong that the host tells itself. *Asked*: `finding()`, the one place where
  each kind says what is wrong, where, and how to fix it.

### Entities and lists

- **Layout** (`layout.rs`): where each of the graph's files is in the spec's layers: its `Place`s, outermost first,
  by the file's number in the graph. *Asked*: `of(file)`. A file is placed as `locate(file)` gives it: one with the
  directory of its stem when its language `joins` them (`wallet.rs` is `wallet`), else itself.
- **Files**, **Code**, **Packages** (`guest/`): what a rule may ask, each answering the interface of `rule.wit` it is
  named for, over the repository; Files and Code over its layout too. Test code is left out of what Code tells, and
  needs that are only indirect out of what Packages tells. What is absent has an empty answer, never an error.
- **Shell** (`shell.rs`): where one check's commands run. It holds the root, the rule's permissions and those it has
  used. *Answers for* running only what the spec lets, only inside the repository. *Asked*: `run` (the `process`
  interface of `rule.wit`), `used()`.
- **Module** (`guest/module.rs`): a rule's module, as the lock has it, linked and ready, with what the rule's line of
  arch.spec lets it run. *Asked*: `check(repository, layout, request) -> Run`.
- **ModuleMap** (`guest/modules.rs`): the module of each rule, by the rule's name; loaded by who calls the host.
- **Guest** (`guest.rs`): a module running for one check, in its sandbox. It reads the repository's files, its error
  stream reaches the person, and it reaches nothing else. Its questions are answered by its Files, Code, Packages and
  Shell.
- **Comment** (`report/comment.rs`): a `linter:allow` comment that may let findings off, with the rules it names that
  have let one off. *Asked*: `let_off(finding)`, `idle(unasked) -> Fault?`.
- **Comments** (`report/comments.rs`): the comments of the graph's files: those wrong in their form, as their faults,
  and the others, as Comments. *Asked*: `let_off(finding)`, by the first that does; `faults(unasked)`.
- **Excepts** (`report/excepts.rs`): one check's `except` globs, with the paths of the findings they let stand.
  *Asked*: `let_stand(finding)`, `faults()`.
- **Report** (`report.rs`): everything one run says: the findings to fix; the accepted ones, left empty for who keeps
  them (sent as `known`); those let stand by a comment or an except (`excepted`); the rules not asked. *Asked*:
  `narrow(paths)`, `all()`.

### Processes

- `lint(repository, modules, trust) -> Report | error`
- `describe(engine, wasm) -> String | error`: what a module says of itself.
- `locate(file) -> spec::File`

## 2. How the smaller make the larger

```
Report ── Finding ── Line
lint
├── Comments ── Comment ── Fault, Finding
├── Excepts ── Fault, Finding
├── Fault ── Finding, Line, Run
└── Run  (one per check that ran, from its Module)
    ModuleMap ── Module ── Guest, Rejection, Run
                           Guest
                           ├── Files ──── Layout
                           ├── Code ───── Layout
                           ├── Packages
                           └── Shell ── Program, Refusal
    Request ── Layout ── locate
```

## 3. The order

Each concept needs only those of a lower layer.

| Layer | Concepts | Needs | Module |
|---|---|---|---|
| 0 | Repository, Trust, and what is given | nothing here | `repository`, `trust` |
| 1 | Layout, Line, Program, Refusal, Rejection | the outside | `layout`, `report`, `shell`, `guest` |
| 2 | Request, Finding, Shell, Files, Code, Packages, Run | Layout; Line; Program, Refusal; Layout; Layout; —; — | `bindings`, `report`, `shell`, `guest` |
| 3 | Guest, Fault, Report | Files, Code, Packages, Shell; Finding, Line, Run; Finding | `guest`, `report` |
| 4 | Module, Comment, Excepts | Guest, Rejection, Run; Fault, Finding; Fault, Finding | `guest`, `report` |
| 5 | ModuleMap, `describe`, Comments | Module; Rejection; Comment | `guest`, `report` |
| 6 | `lint` | ModuleMap, Request, Layout, Comments, Excepts, Fault, Report | `lint` |

`locate` is of `layout`, and asks only the file's language.

The modules need each other one way only: `layout` needs only the outside; `bindings` needs `layout` and
`repository`; `shell` needs `bindings`; `guest` needs `bindings`, `layout`, `repository` and `shell`; `report` needs
`bindings` (a finding as a rule sends it), `layout` (`locate`) and `guest` (`Run`); `lint` needs all of them. There is
no circle between modules, and none between concepts, since every need points to a lower layer.

Four places looked as if they might need each other:

- Guest and Shell: the shell answers the `process` interface of `rule.wit`, so it needs the bindings. They lie below
  both, in `bindings.rs`; the guest holds the shell, and the shell knows no guest.
- Layout and Fault: overlaps and empty layer paths are faults, but the layout only places files. A `Fault` asks the
  spec's `Layers` of the located files itself.
- Code and Layout: `Code` reduces `Several` by asking `layout.of(file)` for the innermost place. The layout asks
  nothing of code.
- Module and Guest: a module is linked to the guest's interfaces and runs one; the guest knows nothing of modules. The
  permissions a check used travel out in its `Run`, so no state is shared between checks.

## 4. The main flows

```
lint(repository, modules, trust):
  layout = Layout(spec, graph)
  asked, unasked = spec.rules parted by trust.lets(rule)
  checks = spec.checks whose rule is asked
  runs = for each of checks, at once: run(check)
  if one failed: the first in spec order, "arch.spec:{line}: {rule}: {cause}"   -- all are collected first
  judge(repository, the (check, run) of those that ran, the names of unasked)

run(check):
  module = modules[check.rule]                                 else fail: "its module is not loaded"
  request = Request(check, repository, layout)
  if request.files is empty: none
  module.check(repository, layout, request)                    -- a Guest in a Store, asked `check`

judge(repository, ran, unasked):
  faults = Fault.unused_permissions(spec, ran)
  comments = Comments(graph.files, spec.rules)
  for each (check, run) of ran, in spec order:
    excepts = Excepts(check)
    for each found of run: finding = Finding.placed(found, check)
      if comments.let_off(finding) or excepts.let_stand(finding): excepted += finding   -- comments first
      else findings += finding
    faults += excepts.faults()
  faults += comments.faults(unasked)
  faults += parse_stops, overlaps, empty_layer_paths, unused_globs, unused_languages, unused_rules,
            excepted_code_files                                -- of the spec and the graph alone
  findings += each fault.finding()                             -- last, so none is let off
  sort findings; equal ones are one

Request(check, repository, layout):
  chain = check.chain; depth = its length (0 at the top); outer = chain without its last
  layers = chain's names; beside = spec.layers.inside(outer); within = spec.layers.inside(chain)
  for each file of graph, by its number:
    places = layout.of(file)
    if the first `depth` places are of the chain's layers:
      instance = places[depth - 1].instance, "" at the top: once in instances
      files += file; untracked += file when Git does not track it; sources += file when in a language and no test

Layout(spec, graph): for each file, spec.layers.place(locate(file))
locate(file): Stem(path) when file's language joins a file with the directory of its stem, else Plain(path)

Files, asked by a rule:
  is_known(p) = p is a file in a language;           exists(p) = p is a file, or one arch.spec ignores
  unit(p) = p's directory ("." at the root) when p's language makes all files of a directory one module, else p
  places(p) = layout.of(p) for a file; else spec.layers.place(Plain(p))   -- placed as written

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
  replacements(path)      = what the package or workspace with that manifest takes instead
  offered(manifest)       = what the workspaces it inherits from offer, by workspace

Shell.run(program, args, directory):
  permission = the first of the rule's that lets program and args            else Refused(NotLet)
  used += permission                                    -- a permission is used once asked, run or not
  dir = root/directory, when directory goes down only ("" is the root)       else Refused(Outside(directory))
  when program has a "/": it goes down only                                  else Refused(Outside(program))
  Program.find(program, dir, root)                                            else Refused(NotFound)
  run it with args in dir: status (-1 when a signal ended it), output and errors as text, bytes that are no text
  replaced                                                                    else Refused(NotStarted)

Module.load(engine, rule, wasm):
  a component of wasm                                   else fail: "loading rule `{rule}`: {cause}"
  linked to WASI and the guest's interfaces             else fail: Rejection OtherVersion
  with rule's commands as its permissions

describe(engine, wasm):
  instantiate wasm with every import a trap, and ask `about`   else fail: "is not a rule: {cause}"

Comments(files, rules):
  each comment of each file, in order:
    naming no rule: CommentWithoutRule; else naming one rules has not: CommentUnknownRule (the first);
    else saying no why: CommentWithoutReason; else a Comment
Comment.let_off(finding):
  when finding is in its file, on its lines (with -file, every line and none), of a rule it names: that rule is
  marked as reached, and the finding is let off
Comment.idle(unasked): the first rule it names that it never reached and that is not unasked: CommentLetsOffNothing

Excepts.let_stand(finding): when a glob of the check's excepts matches finding.path: covered += path
Excepts.faults(): each glob matching none of covered: UnusedGlob, at its except's line

Report.narrow(paths):
  no paths: all stay; else, with "." read as the root, in findings, accepted and excepted a finding stays when
  it is of arch.spec, or its path is inside one asked, or holds one
```

## 5. Where the cases differ

- **Target**: `File`, `Several(files)`, `External(name)`, `Library(name)` or `Unknown`. `Several` alone is reduced,
  and it stays `Several` however many files are left. A new kind is one more case, given to rules as it is.
- **A check**: it ran, giving a `Run`; it did not run, as its layer has no file (`None`); or it failed. A check of a
  rule not asked is not run at all.
- **Program**: `Repository(name, file)`, when the name has a `/`: looked for on disk in the directory, then each one
  above it to the root (`node_modules/.bin/eslint` asked in `web/app` is `web/node_modules/.bin/eslint`).
  `System(name)`, when it has none: what the system runs by that name.
- **Refusal**, answered to the guest, which decides what to do: `NotLet` ("the spec does not let this rule run
  `{words}`"), `Outside` ("`{path}` is not in the repository"), `NotFound` ("there is no `{program}` in or above the
  directory") and `NotStarted` ("running `{program}`: {error}"), when the shell let it and it did not start.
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
  | UnusedPermission | the runs | `spec` | the rule's | lets `{rule}` run `{command}`, which it does not | remove it |
  | ExceptNamesCodeFile | the spec and graph | `spec` | the except's | excepts {file}, which can say so itself | a comment there: linter:allow <rule> -- <why> |
  | CommentWithoutRule | Comments | `allow`, the file | the comment's | names no rule | linter:allow <rule> -- <why>, or remove it |
  | CommentUnknownRule | Comments | `allow`, the file | the comment's | names `{rule}`, which is no rule of arch.spec | the same |
  | CommentWithoutReason | Comments | `allow`, the file | the comment's | does not say why | the same |
  | CommentLetsOffNothing | Comment | `allow`, the file | the comment's | lets `{rule}` off, which finds nothing here | the same |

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
- Ignored files are out of the layout, the requests, the parse faults and the comments judged; an ignored file still
  exists, and is placed as written.
- At the top, the layers beside and the layers inside are both every layer of the spec, at any depth.
- "Any language here" is any language of the graph, which has the spec's.
- A program is looked for on disk, not among the files as read: a program is often a file the reading leaves out.
- Every rule of the spec has its module, as the caller loads them from the spec; a check whose rule has none fails.
- The host's own findings are of the rules `parse`, `allow` and `spec`, which arch.accepted names too.
- Paths arrive relative to the root. The root is `.` where a finding or a narrowing names it, and `""` where a
  directory is asked; `.` as a directory goes nowhere down, and is refused.
