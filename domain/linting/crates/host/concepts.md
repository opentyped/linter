# The host's concepts

The host lays the spec's layers over the repository, runs each check's rule as a guest in a sandbox, and judges what
the guests found into one report.

## 1. The concepts

**From outside**, used as given and never changed: `Repository` (its root; its files, each with its language, whether
it is a test, its parse stop, and whether arch.spec ignores it or Git tracks it; the code of each file, with which
declarations are tests; packages, manifests and workspaces; the `Allow` comments), `Spec` (`Layer`, `Rule`, `Check`,
languages, `ignore` and `tests` globs, each with its line), `Language` (which names its `Unit` and the kinds it tells
whole), `Path` (relative to the root, `.` the root), `Glob`, `Level`, `Target` (where a name leads) and `Trust`, which
says whether programs may run.

### Values

- **Line**: a line of a file, counted from 1. *Answers for* the absence of a line: it is `none`, never 0. It is
  shown as 0 only where a finding is printed, and `none` comes before line 1.
- **Words**: a command as its words, program first. *Asked*: `starts_with(words)`.
- **Location**: where a path is, for layers. It holds the path and its language's `Unit` (`File` for a path in no
  language or no file, so that such a path is placed as written). *Asked*: `layer_path()` (`wallet.rs` gives
  `wallet` when the file is one with its directory), `module()` (the directory, `.` at the root, when the directory is
  the module; otherwise the path itself), `one_with_directory()`.
- **Paths**: the paths a narrowing asks for. *Asked*: `keeps(path)`: the path is one of them, is inside one or holds
  one; every path when none is asked or `.` is among them.
- **Finding**: one thing wrong, at a place. It holds a path, a line, the rule, what is wrong, how to fix it and the
  spec line. *Answers for* its own order: by path, then line, then the rest, so that two equal findings are one.
  *Asked*: `placed(check)` (no path becomes `.`; on arch.spec, its line becomes the check's; the spec line is the
  check's), `of_spec()`.
- **Permission**: one `run "…"` a rule has in arch.spec. It holds its words. *Asked*: `lets(words)`: the words start
  with its own.
- **Program**: what a command runs, found from the directory it runs in.
- **Exit**: how a command ended. It holds the status (-1 when a signal ended it), the output and the errors, as text
  in which bytes that are no text are replaced.
- **Refusal**: why a command is not run.
- **Rejection**: why a module is not run.

### Entities and lists

- **Instance**: one directory or file that a layer path matched. Its identity is the layer with the path it matched;
  the top instance, of no layer, is `""`, the root. It holds its level and the files it has.
- **Placement**: the instances that have a path, outermost first, each with its level. *Asked*: `innermost()`.
- **Overlap**: two layers beside each other that both match files. It holds the first layer, the later one and the
  files the first has that the later matches too, in path order.
- **Layout**: the spec's layers laid over the repository's files that are not ignored. It holds the tree of
  instances, the `Overlap`s and the layer paths that matched no file. *Asked*: `place(path) -> Placement`,
  `instances(layer)`, `files(layer)`, `overlaps()`, `empty_paths()`.
- **Scope**: what one check covers. *Answers for* what a rule is given before it asks: the names of the check's layer
  and of those around it, the layers beside it and inside each as paths, the layers inside it, the instances that
  hold a file, the files, the code files among them and the untracked ones among those. *Asked*: `is_empty()`.
- **Code**: one file's code as rules see it, the test code taken out. It holds the declarations, syntax pieces and
  names left, numbered again, every reference mapped to the new numbers (`none` where it was to test code), and each
  `Several` target reduced. A test file, a file in no language and a path that is no file have an empty `Code`.
- **CodeMap**: the `Code` of every file, by path.
- **Codebase**: the repository as rules may see it. It holds the `Repository`, the spec's languages, the `Layout` and
  the `CodeMap`. *Answers for* what is hidden from rules: test code, needs that are only indirect, and `Several`
  beyond one file per innermost instance. *Asked*: every question of a path, of code, of languages and of packages
  that the requirements list (section 4). What is absent has an empty answer, never an error.
- **Permissions**: the permissions of one rule. *Asked*: `letting(words)`: every one that lets the words.
- **Shell**: where one check's commands run. It holds the root, the rule's `Permissions` and those it has used.
  *Answers for* running only what the spec lets, only inside the repository. *Asked*: `run(directory, words)`,
  `used()`.
- **Module**: a rule as the lock has it, built apart. It holds the bytes and the interface version they were built
  for. *Asked*: `rejection()`, `describe() -> Description`.
- **Guest**: a module running in its sandbox for one check. It reads the repository's files, its error stream reaches
  the person, and it can reach nothing else. Its questions are answered by the `Scope`, the `Codebase` and the
  `Shell`. *Asked*: `check() -> Outcome`.
- **Outcome**: what one check came to.
- **Allows**: the `linter:allow` comments of the files not ignored. It holds, for each comment and rule it names,
  whether a finding of that rule fell in its reach. *Asked*: `let_off(finding) -> Allow?`, `faults(spec, not_asked)`.
- **Excepts**: one check's `except` globs. It holds which of them let a finding stand. *Asked*:
  `let_stand(finding) -> Glob?`, `faults(repository, ran)`.
- **Suppression**: a finding that is let stand, with what let it: `Comment(allow)` or `Except(glob)`.
- **Fault**: something in the spec or the repository that the host itself tells. *Asked*: `finding()`.
- **Findings**: the findings to fix, kept in their one order and without equal entries. *Asked*: `add(finding)`,
  `retain(paths)`.
- **Report**: everything one run says. It holds the `Findings` to fix, the `Suppression`s, the rules not asked, and
  the accepted findings, left empty. *Asked*: `narrow(paths)`.

### Processes

- `lint(spec, repository, modules, trust) -> Report | Failure`
- `describe(module) -> Description | Rejection`
- `locate(path, repository) -> Location`

## 2. How the smaller make the larger

```
Report
├── Findings ── Finding ── Line, Path
├── Suppression ── Finding, Allow | Glob
├── Fault ── Finding, Overlap, Permission
├── Allows ── Allow (outside), Finding
├── Excepts ── Glob (outside), Finding
└── Outcome  (one per check, from a Guest) ── Finding, Permission
    Guest
    ├── Module ── Rejection
    ├── Scope ── Layout ── Instance, Overlap, Placement ── Instance
    │                  └── Location ── Path, Unit
    ├── Codebase ── CodeMap ── Code ── Target
    │           └── Layout, Location, Repository
    └── Shell ── Permissions ── Permission ── Words
             ├── Program
             ├── Exit
             └── Refusal
```

## 3. The order

Each concept needs only those of a lower layer.

| Layer | Concepts | Needs | Module |
|---|---|---|---|
| 0 | Repository, Spec, Language, Unit, Path, Glob, Level, Target, Trust | nothing here | given |
| 1 | Line, Words, Paths, Program, Exit, Refusal, Rejection, Location, Instance | the outside | `finding`, `shell`, `layout`, `guest` |
| 2 | Finding, Permission, Placement, Overlap, Module | Line; Words; Instance; Rejection | `finding`, `shell`, `layout`, `guest` |
| 3 | Findings, Suppression, Permissions, Layout | Finding; Permission; Location, Instance, Placement, Overlap | `finding`, `shell`, `layout` |
| 4 | Scope, Code, Shell, Outcome | Layout; Layout; Permissions, Program, Exit, Refusal; Finding, Permission | `layout`, `code`, `shell`, `guest` |
| 5 | CodeMap | Code | `code` |
| 6 | Codebase | CodeMap, Layout, Location | `code` |
| 7 | Guest, `describe` | Module, Scope, Codebase, Shell, Outcome | `guest` |
| 8 | Allows, Excepts, Fault | Finding; Finding; Finding, Overlap, Permission | `report` |
| 9 | Report, `lint` | Findings, Suppression, Fault, Allows, Excepts, Guest | `report` |

`locate` is of `layout`, and asks only `Location`.

The modules need each other one way only: `finding`, `shell` and `layout` need only the outside; `code` needs
`layout`; `guest` needs `finding`, `layout`, `code` and `shell`; `report` needs all of them. There is no circle
between modules, and none between concepts, since every need points to a lower layer.

Four places looked as if they might need each other:

- Layout and Finding: an overlap is told as a finding, but `Layout` only knows `Overlap`s. A `Fault`, in `report`,
  turns each into a finding.
- Code and Layout: `Code` reduces `Several` by asking `Layout.place(file).innermost()`. `Layout` asks nothing of code.
- Module and Guest: a guest is made of a module; the module knows nothing of guests.
- Guest and Shell: the guest calls the shell, and the shell returns `Exit` or `Refusal` and never calls back. The
  permissions a check used travel out in its `Outcome`, so no state is shared between checks.

## 4. The main flows

```
lint(spec, repository, modules, trust):
  layout   = Layout.lay_out(spec, repository)
  codebase = Codebase(repository, spec.languages, layout, CodeMap(repository, layout))
  outcomes = for each check in spec.checks, at once, kept in spec order:
      rule = spec.rule(check.rule)
      if not trust.lets_programs() and rule.permissions not empty: NotAsked(rule)
      else:
        scope = Scope(check, layout, repository)
        if scope.is_empty(): Empty
        else if rejection = modules[rule].rejection(): Failed(check, rejection.cause)
        else Guest(modules[rule], check, scope, codebase,
                   Shell(repository.root, Permissions(rule.permissions))).check()
  if failed = the first Failed in spec order: stop with Failure("arch.spec:{check.line}: {rule}: {cause}")
  allows = Allows(repository.allow_comments of files not ignored)
  to_fix = Findings(); let_stand = []
  for each Ran(check, findings, used) in spec order:
    excepts[check] = Excepts(check)
    for each finding in findings:
      finding = finding.placed(check)
      if allow = allows.let_off(finding):            let_stand += Suppression(finding, Comment(allow))
      else if glob = excepts[check].let_stand(finding): let_stand += Suppression(finding, Except(glob))
      else to_fix.add(finding)
  not_asked = the rules of NotAsked outcomes, once each, in spec order
  for each fault in faults(spec, repository, layout, outcomes, allows, excepts, not_asked):
    to_fix.add(fault.finding())                      -- the host's own findings are never let off
  Report(to_fix, let_stand, not_asked, accepted = [])

faults(spec, repository, layout, outcomes, allows, excepts, not_asked):
  ParseStop(file, stop)        for each file not ignored whose repository.parse_stop(file) is given
  Overlap(overlap)             for each in layout.overlaps()
  EmptyLayerPath(layer, path)  for each in layout.empty_paths()
  UnusedGlob(glob)             for each ignore or tests glob of spec matching none of repository.files
  UnusedLanguage(language)     for each of spec.languages with no file and no manifest in repository
  UnusedRule(rule)             for each of spec.rules that no check of spec names
  UnusedPermission(rule, p)    for each rule with a Ran outcome, each p of rule.permissions in the used of none of them
  excepts[check].faults(repository, ran)    for each check, ran = whether its outcome is Ran
  allows.faults(spec, not_asked)

Layout.lay_out(spec, repository):
  top = Instance("", level domain, files = repository.files not ignored)
  for each file of top: each instance of place(file) has the file
  overlaps: for each file, at each depth of place(file), each later layer beside the one that has it whose path
            matches the file too: Overlap(first, later) += file           -- one Overlap a pair
  empty_paths: each (layer, path) whose path, under each instance of the layer around it, matches none of that
               instance's files                                           -- counted before the first layer takes them

Layout.place(path):            -- ends: the layer tree is finite and each step goes one deeper
  location = locate(path, repository); within = top; placement = []
  loop:
    instance = among the layers inside within's layer, in spec order, the first one with a path that, under
               within's path, matches location.layer_path() or a directory above it; the instance is what it matched
    if none: return placement
    instance.level = its layer's level, else within's level
    placement += instance; within = instance

locate(path, repository):
  Location(path, repository.language(path).unit() when path is a file in a language, else File)

Scope(check, layout, repository):  -- layer = check.layer, none at the top
  around    = names of layer's outer layers and its own, outermost first        (none at the top)
  beside    = the layers beside layer, itself among them, and those inside each at any depth, as paths
              relative to the layer around them                                 (none at the top)
  inside    = the layers inside layer at any depth, as paths relative to it     (all at the top)
  instances = layout.instances(layer) that have a file                          ("" at the top)
  files     = layout.files(layer)
  code      = files in a language and not tests, by repository
  untracked = code that Git does not track, by repository
  is_empty() = files is empty

Code(file, repository, layout):
  if not a file, or repository.is_test(file), or in no language: empty
  keep the declarations repository does not call tests, and the pieces and names outside them
  number declarations and pieces again in order; map every reference to the new number, none where it was removed
  each name whose target is Several(files): Several(reduce(files)), the declaration it reaches kept only if kept
  reduce(files) = for each instance that is layout.place(f).innermost() of some f, the first such f in path order,
                  then the first f in path order whose placement is empty

Codebase, asked by a rule:
  of a path:  in_language(p) = repository.language(p) given;  exists(p) = repository has the file (ignored too)
              module(p) = locate(p).module();                  layers(p) = layout.place(p)
  of code:    declarations(file), members(declaration), pieces(file), names(file) = code_map[file]
              tells_all(file, kind) = file in no language, or repository.language(file).tells_all(kind)
              has_kind(kind) = any of the spec's languages has kind
  of packages: package(file), needs(manifest), instead(manifest or workspace), inherited(manifest)
              = repository's answers, needs that are only indirect left out
  to run:     shell.run(directory, words)

Guest.check():
  the module's check, given check.settings and the scope; its questions go to scope, codebase and shell
  -> Ran(check, findings, shell.used()) | Failed(check, cause)

describe(module):
  if rejection = module.rejection(): rejection
  else module.describe()          -- in a sandbox with no repository, reaching nothing

Shell.run(directory, words):
  dir = root when directory is "" or "."; else directory, when it stays inside the root   else Refused(Outside)
  lets = permissions.letting(words)
  if lets empty: Refused(NotLet)
  used += lets                                   -- a permission is used once asked, run or not
  program = Program.find(words.first, dir)       else Refused(NotFound)
  Exit(program.run(words.rest, dir))

Allows.let_off(finding):
  every (comment, rule) with rule = finding.rule whose reach holds the finding is marked as reached
  -> the first such comment, in its file's line order, or none     -- a finding is let off once
  reach: in the comment's file, on its lines; with -file, every finding on the file, those with no line too

Allows.faults(spec, not_asked):
  each comment naming no rule: CommentWithoutRule
  each rule named that spec has not: CommentUnknownRule
  each comment saying no why: CommentWithoutReason
  each (comment, rule) of a rule spec has, not in not_asked, never reached: CommentLetsOffNothing

Excepts.let_stand(finding):
  the first glob that matches finding.path or a directory holding it, marked as used; or none

Excepts.faults(repository, ran):
  each glob never used, when ran: ExceptCoversNothing
  each glob that is a path, without a wildcard, of a file in a language: ExceptNamesCodeFile

Report.narrow(paths):
  to_fix.retain(paths); let_stand keeps its suppressions whose finding is kept
  a finding is kept when finding.of_spec() or paths.keeps(finding.path)
```

## 5. Where the cases differ

- **Target**: `File`, `Package(name)`, `Std(root)`, `Unknown` or `Several(files)`. What every kind shares is that a
  name leads to it. `Several` alone is reduced, and it stays `Several` however many files are left. A new kind is one
  more case, given to rules as it is.
- **Outcome** of a check: `Ran(check, findings, used)`, `NotAsked(rule)`, `Empty` or `Failed(check, cause)`. Each kind
  holds what it alone needs.
- **Program**: `Repository(path)`, when the first word has a `/`: looked for on disk in the directory, then each one
  above it to the root (`node_modules/.bin/eslint` asked in `web/app` is `web/node_modules/.bin/eslint`).
  `System(name)`, when it has none: what the system runs by that name.
- **Unit**, a language's say on files and modules: `File`, `Directory` (Go: the directory is the module) or
  `FileAndDirectory` (Rust: `wallet.rs` is one with `wallet/`). `layer_path()`, `module()` and `one_with_directory()`
  follow from it.
- **Refusal**, answered to the guest, which decides what to do: `Outside` ("`{directory}` is outside the
  repository"), `NotLet` ("the spec does not let this rule run `{words}`"), `NotFound` ("`{program}` is not found").
- **Rejection**, which stops the module: `OtherVersion` ("built for another version of the linter: `linter upgrade`
  takes this one's, and a rule of one's own is built again") and `NotARule` ("is not a rule").
- **Suppression**: `Comment(allow)` or `Except(glob)`.
- **Fault**, the host's own findings: each kind is a question asked of its owner, turned into a finding with rule
  `linter`, never let off. On arch.spec its spec line is its line; elsewhere it is `none`.

  | Kind | Owner | Path | Line | What is wrong | How to fix |
  |---|---|---|---|---|---|
  | ParseStop | Repository | the file | the stop; `none` when none of it parses | does not parse from here: that part is not checked | make it parse |
  | Overlap | Layout | arch.spec | the later layer's | `{first}` and `{later}` both have `{file}` and `{n}` more (without "and … more" when none) | let only one of them match these files |
  | EmptyLayerPath | Layout | arch.spec | the layer's | nothing is at `{path}` of `{layer}` | correct or remove the path |
  | UnusedGlob | Spec, Repository | arch.spec | the glob's | `{glob}` matches no file | correct or remove the glob |
  | UnusedLanguage | Spec, Repository | arch.spec | the language's | no file or manifest is in `{language}` | remove the language |
  | UnusedRule | Spec | arch.spec | the rule's | no check uses `{rule}` | add a check or remove the rule |
  | UnusedPermission | Outcomes | arch.spec | the rule's | lets `{rule}` run `{words}`, which it does not | remove the permission |
  | ExceptCoversNothing | Excepts | arch.spec | the check's | `{glob}` covers nothing | remove the except |
  | ExceptNamesCodeFile | Excepts | arch.spec | the check's | `{glob}` names a code file, which can say so itself | use a `linter:allow` comment in it |
  | CommentWithoutRule | Allows | the file | the comment's | names no rule | name the rules it lets off |
  | CommentUnknownRule | Allows | the file | the comment's | names `{rule}`, which arch.spec has not | name a rule of arch.spec |
  | CommentWithoutReason | Allows | the file | the comment's | does not say why | say why |
  | CommentLetsOffNothing | Allows | the file | the comment's | lets `{rule}` off, which finds nothing here | remove it |

  One more fault is one more kind with its own owner, and the others do not change.

## Decided

- Permissions are judged per rule, over all its checks that ran, and the finding goes on the rule's line. Every
  permission that lets a command counts as used.
- Comments let findings off before excepts. An except that covers only findings a comment already lets off covers
  nothing, and is told.
- A comment lets a rule off where it finds nothing when no finding of that rule falls in its reach, whichever comment
  let it off. Only rules that were not asked are spared this.
- An except that covers nothing is told only of a check that ran; one that names a code file is told of every check.
  A code file is a file in a language, tests among them, since any such file can carry a comment.
- Checks may run at once. The checks after the earliest known failure may be abandoned. The checks before it are
  always awaited, so that the first failure in spec order is the one told. A rejected module fails its check.
- `describe` rejects a module built for another version, as `lint` does.
- Declarations are numbered again too, just as pieces are. A name that reaches a test declaration keeps its file and
  reaches no declaration. Test code in a source file is what lies in a declaration the repository calls a test.
- `Several` reduced to one file stays `Several`: it still says that several files write it together.
- A need that is only indirect is left out of a manifest's needs.
- Ignored files are out of the layout, the scopes, the parse faults and the comments judged; an ignored file still
  counts as there, and is placed as written. A layer path is told empty when it matches no file that is not ignored.
- A layer's inner paths are matched relative to each instance of the outer layer. An instance's level is its
  layer's, else that of the instance around it; the top's is domain.
- The layers inside a check's layer are given at any depth; the layers beside it, at the top, are none.
- "Any language here" is any language arch.spec names.
- A program is looked for on disk, not among the files as read: a program is often a file the reading leaves out.
- Every rule of the spec has its module, as given; an absent one is not a case.
- Paths arrive relative to the root. The root itself is `.`, and `""` too where a directory is asked.
