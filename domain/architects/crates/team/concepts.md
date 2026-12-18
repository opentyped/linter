# The architects: concepts

A team of architects, each a definition read from a file or carried by the program; their order; whether the work
of each holds; and what is asked of them: the roster, the plan, the brief, and the team's order for the notes.
Nothing here runs an agent.

## 1. The concepts

### Values

- **`Name`**: what an architect is called. It alone says who is meant, in `after`, in a refusal and on a note.
- **`Path`**: a place in the repository, counted from its root, held without a trailing `/`; the root is `.`.
  Asked: `parent()`, `join(text)`.
- **`Glob`**: a pattern of paths. `Glob::parse(text) -> Glob | none`: none when empty or not well formed.
- **`Rule`**: the name of a rule of the spec.
- **`Skill`**: a named text an architect is given whole.
- **`Subject`**: what is judged: `Directory(Path)` or `Whole`. It alone answers what `{subject}` becomes:
  `{subject}/` is `dir/` or nothing; a lone `{subject}` is `dir` or `.`. `Subject::of(Path?)`: none, or the root,
  is `Whole`.
- **`Template`**: a text in which `{subject}` may stand. Asked `render(Subject) -> text`, asking the subject.

### From outside

Three things this package asks and never makes. Each is a port the program fills.

- **`Repository`**: the files of the repository. `root()`, `is_file(Path)`, `read(Path) -> text | absent`.
- **`Index`**: what the indexing knows of the files. `has_code(Path)`: whether files of a language that are no
  tests are under it; `forget(Name, Subject)`: removes the notes that author signed on the code of the subject,
  tests aside, and all of them for `Whole`.
- **`Spec`**: the arch.spec in force. `Spec::find(Path) -> Found(Spec) | Absent | Unreadable(why)`, there or
  above, not above the root. `architects() -> [Path]`; `rules() -> [Rule]`, all it checks with; `running() ->
  [Rule]`, those of them that run programs; `problems() -> count`, what `check` finds without the rules that run
  programs, accepted ones not counted, and one more when the spec is not as `linter fmt` writes it; `accepted() ->
  count`, problems accepted and still there.

### Being done

- **`Lack`**: one thing still missing for an architect's work to hold, said in one line. Kinds: `NoFile(Path)`
  "there is no `p`", `Unchecked(Rule)` "nothing is checked with `r`", `Found(count)` "`check` finds 3", `NoSpec`
  "there is no arch.spec".
- **`Condition`**: one thing an architect says of being done. Kinds: `File(Template)`, `Checked(Rule)`, `Clean`.
  It alone answers `lack(Subject, Repository, Spec?) -> Lack | none`.
- **`Status`**: whether an architect's work holds: `Holds` or `ToDo([Lack])`, the lacks in the order of its
  conditions, `NoSpec` once, where it first comes.

### Refusal

- **`Defect`**: why one definition is refused, with its line: `Unreadable(why)` (no such file, not YAML, a field
  unknown or missing); `Idle` "has nothing to do"; `BadGlob(text)` "`x` is no glob"; `NoSkill(Name, Path)` "there
  is no skill `naming`: arch/skills/naming.md is not there"; `Contradiction(which)` (see Decided); `NotDone`
  "changes files and does not say when it is done"; `Taken(Name)` "another architect of the spec is called `x`".
- **`Refusal`**: why a question has no answer; every question gives one or its answer. Kinds: `Unreadable(why)`
  of the spec; `Invalid(Path, Defect)`; `Unknown { who, after }` "`c` comes after `lost`, and no architect is
  called so"; `Circle([(Name, Name)])` "`a` after `b`, and `b` after `a`"; `NoCode(Path)` "there is no code in
  `docs`"; `Nobody(Name)` "no architect is called `x`"; `NotYet(Name, [Lack])` "`requirements` comes first: there
  is no …".

### The architect

- **`Phase`**: the part of the team's work an architect takes, in this order: `Writing`, `Reviewing`, `Summing`.
- **`Waits`**: whom an architect comes after: `On([Name])` or `All` (`*`). Held by the one who waits. Asked
  `names()`, and `after()`: "after a, b", or nothing for `On([])` and `All`.
- **`Sight`**: how an architect sees the code: `Tools` (every tool of the MCP server, the root as their directory)
  or `Files([Template])` (those, nothing else, no tool). Asked `describe(Subject, root)`.
- **`Role`**: the kind of work an architect does; the one place where architects differ (section 5). `Author {
  changes, done }`, `BlindAuthor { changes, reads, done }`, `Reviewer`, `Summarizer`; `changes` and `reads` are
  `[Template]` that are globs, `done` is `[Condition]`. Asked: `phase()`, `sight()`, `status(Subject, Repository,
  Spec?) -> Status`, `state(Status) -> text`, `ending(Name, Subject) -> text`, `changes(Subject) -> [text]`.
- **`Architect`** (entity, identity `Name`): one member of the team. Holds name, purpose, `Waits`, `Role`, task
  (`Template`), skills (`[Skill]`, in its order). What it is asked of its work it asks its role.
  `Architect::read(text, skill: Name -> text | absent) -> Architect | Defect`.

### The team

- **`Builtin`**: the team that comes with the program: its definitions and skills, written in the program, read
  with `Architect::read` as the spec's are. `Builtin::team() -> [Architect]`.
- **`Team`** (collection of `Architect`, in order): the architects who judge, in their order. Alone answers the
  order. `Team::assemble(spec's [Architect], builtin [Architect]) -> Team | Refusal`; `get(Name) -> Architect |
  Nobody`; `awaited(Architect) -> [Architect]`, in team order: those it names, and for `All` every one not after
  `*`; `in(Phase) -> [Architect]`; `names() -> [Name]`.

### The answers

- **`Roster`**: the team listed with whose work holds, the rules it does not ask about, the accepted count.
  `Roster::of(Team, Repository, Spec?)`.
- **`Plan`** (list of `Step`): the steps in which one's own agents do the team's work. `Step` is `Alone(Architect,
  Status, [glob])`, `Together([Architect])` or `Last([Architect])`; empty ones are left out; numbered when shown.
  `Plan::of(Team, Repository, Spec?)`.
- **`Brief`**: all one architect is told, in sections. `Brief::of(Architect, Subject, Status, root)`.

### Questions

- **`Question`**: one thing the program can be asked. `Architects`, `Plan`, `Architect { name, directory? }`; and
  `Order`, asked by the program that shows notes, which is no tool and no command. Each has its description,
  written once and given as is to the MCP server and to the command line. Asked `answer(directory, Repository,
  Index) -> text | [Name] | Refusal`: `directory` is where it is asked: the one the command line runs in, or the
  one an MCP tool is given, as every tool of the server is.

## 2. How the smaller make the larger

```
Question ─┬ Roster, Plan, Brief ─ Team ─ Architect ─┬ Name, Waits ─ Name
          │                       Builtin ┘         ├ Role ─┬ Phase, Sight ─ Template ─ Subject ─ Path
          │                                         │       ├ Status ─ Lack ─ Path, Rule
          │                                         │       └ Condition ─ Template, Rule, Lack
          │                                         └ Skill ─ Name
          └ Refusal ─ Defect, Lack, Name, Path
            Repository, Index, Spec (outside)
```

## 3. The order

What each needs:

| Concept    | Needs                                                            |
|------------|------------------------------------------------------------------|
| Path, Name, Rule, Glob | nothing                                              |
| Skill      | Name                                                             |
| Subject    | Path                                                             |
| Template   | Subject                                                          |
| Repository, Index, Spec | Path, Name, Subject, Rule                           |
| Lack       | Path, Rule                                                       |
| Condition  | Template, Rule, Lack, Subject, Repository, Spec                  |
| Status     | Lack                                                             |
| Defect     | Name, Path                                                       |
| Refusal    | Defect, Lack, Name, Path                                         |
| Phase      | nothing                                                          |
| Waits      | Name                                                             |
| Sight      | Template, Subject, Path                                          |
| Role       | Template, Condition, Status, Phase, Sight, Subject, Repository, Spec |
| Architect  | Name, Waits, Role, Template, Skill, Glob, Condition, Rule, Defect |
| Builtin    | Architect                                                        |
| Team       | Architect, Phase, Name, Refusal                                  |
| Roster, Plan | Team, Architect, Status, Phase, Repository, Spec               |
| Brief      | Architect, Subject, Status, Sight, Skill, Path                   |
| Question   | all of the above                                                 |

| Layer | Concepts                                                    | Module                      |
|-------|-------------------------------------------------------------|-----------------------------|
| 0     | Name, Path, Glob, Rule, Skill, Subject, Template            | `name`, `subject`, `skill`  |
| 1     | Repository, Index, Spec                                     | `outside` (ports only)      |
| 2     | Lack, Condition, Status                                     | `done`                      |
| 3     | Defect, Refusal                                             | `refusal`                   |
| 4     | Phase, Waits, Sight, Role, Architect                        | `architect`                 |
| 5     | Builtin; Team                                               | `builtin`, `team`           |
| 6     | Roster, Plan, Brief                                         | `roster`, `plan`, `brief`   |
| 7     | Question                                                    | `questions`                 |

No circle: each needs only those below it. `Condition` asks `Spec` and `Repository`, never an architect. `Status`
is a value of lacks and judges nothing: the architect's role makes it, so the team never judges and the answers
ask each architect. `Refusal` names a `Name` and a `Lack`, never an `Architect`, so reading one can be refused.
`Architect::read` gives a `Defect`, not a refusal: the file it came from is the asker's to add. `Architect` does
not know `Team`: whom it waits on is names. `Builtin` and `Team` do not know each other; `Roster`, `Plan` and
`Brief` do not know each other. Nothing knows the questions.

## 4. The main flows

```
Architect::read(text, skill):
  fields = YAML of text                       # not YAML, a field unknown, or no name or purpose: Unreadable(why)
  if task is empty or missing: Idle
  each text of changes and reads: Glob::parse(text, {subject} as one segment)   # none: BadGlob(text)
  skills = each name: skill(name)                                               # absent: NoSkill(name, where)
  waits = after missing: On([]); "*": All; names: On(names)  # "*" among names: Contradiction
  role  = waits is All:     Summarizer          # changes, reads or done given: Contradiction
          changes empty:    Reviewer            # reads or done given: Contradiction
          done empty:       NotDone
          reads given:      BlindAuthor { changes, reads, done }
          else:             Author { changes, done }
  Architect { name, purpose, waits, role, task, skills }

open(directory, repository):
  spec = Spec::find(directory)                # Unreadable(why): refuse; Absent: none
  given = []
  each path p of spec.architects():
    text = repository.read(p)                 # absent: Invalid(p, Unreadable("there is no such file"))
    skill = name -> repository.read(p.parent().parent().join("skills/<name>.md"))   # for p in the root: skills/<name>.md
    a = Architect::read(text, skill)          # Defect d: Invalid(p, d)
    if given has a.name: Invalid(p, Taken(a.name))
    given += a
  (spec, Team::assemble(given, Builtin::team()))

Team::assemble(spec_architects, builtin):
  given = spec_architects ++ (builtin without those whose name the spec gave)
  each a of given, each n of a.waits.names(): if given has no n: Unknown { a.name, n }
  walk from each a of given, in order, depth first through awaited(a) in team order:
    the first architect met twice on the path closes a circle: Circle(its edges, in walk order)   # a after a too
  order = each phase of Writing, Reviewing, Summing:
            again and again, take the first in given order of this phase whose awaited ones of this phase
            are all taken                                     # awaited ones of other phases are not looked at
  Team(order)

role.status(subject, repository, spec):
  Reviewer, Summarizer: Holds
  lacks = each c of done: c.lack(subject, repository, spec), NoSpec kept once
  Holds when none, else ToDo(lacks)

condition.lack(subject, repository, spec):
  File(t):    p = Path(t.render(subject)); repository.is_file(p) ? none : NoFile(p)
  Checked(r): no spec: NoSpec; spec.rules() has r ? none : Unchecked(r)
  Clean:      no spec: NoSpec; n = spec.problems(); n = 0 ? none : Found(n)

Architects.answer(directory):
  (spec, team) = open(directory)
  Roster::of(team, repository, spec):
    each a of team: s = a.role.status(Whole, repository, spec)
      line "{a.name} ({a.role.state(s)}{", " + a.waits.after() when there is one}): {a.purpose}"
      each lack of s: one line, indented
    with a spec: running = spec.running(); when some: "not asked here, as they run programs: `a`, `b`; `linter
      check` runs them"; n = spec.accepted(); when n > 0: "n accepted problems are still there"

Plan.answer(directory):
  (spec, team) = open(directory)
  Plan::of(team, repository, spec):
    each a of team.in(Writing): Alone(a, a.role.status(Whole, …), a.role.changes(Whole))
    Together(team.in(Reviewing)); Last(team.in(Summing)); drop empty; number

Architect { name, directory? }.answer(directory):
  (spec, team) = open(directory)
  subject = Subject::of(directory?)                          # the subject's path is from the root
  if subject is Directory(p) and not index.has_code(p): NoCode(p)
  a = team.get(name)                                         # Nobody(name)
  each b of team.awaited(a), in team order:
    if b.role.status(subject, repository, spec) is ToDo(lacks): NotYet(b.name, lacks)   # the first only
  index.forget(a.name, subject)
  Brief::of(a, subject, a.role.status(subject, repository, spec), repository.root())

Order.answer(directory):
  (spec, team) = open(directory); team.names()

Brief::of(a, subject, status, root):
  who:     a.name, a.purpose, a.task.render(subject)
  sight:   a.role.sight().describe(subject, root)
  subject: Directory(p): "judge `p`; look anywhere to understand it"; Whole: left out
  ending:  a.role.ending(a.name, subject)
  status:  Author, BlindAuthor: ToDo(lacks): the lacks; Holds: "done as far as the linter can tell: look whether
           it still is right"; Reviewer, Summarizer: left out
  skills:  each skill of a, whole, in its order
```

## 5. Where the cases differ

**`Role`.** All share name, purpose, waits, task, skills. Each says, in its own place: its phase, its sight, its
status, its state in the roster, its ending, its step.

| Role        | Phase     | Sight        | Status            | Roster state                       | Ending                                                     | Step     |
|-------------|-----------|--------------|-------------------|------------------------------------|------------------------------------------------------------|----------|
| Author      | Writing   | Tools        | of its `done`     | holds / to do                      | changes only its own, named; proposes the rest; takes what is easiest to undo where it would ask; answers what it changed, line by line, what it would have asked, and whether `check` is clean | Alone |
| BlindAuthor | Writing   | Files(reads) | of its `done`     | holds / to do                      | writes only its own, named; decides where it would ask, and the brief says it; answers what it wrote | Alone |
| Reviewer    | Reviewing | Tools        | always holds      | says what is wrong                 | changes nothing; notes on the very thing it is about, signed by its name, what is wrong, why it matters and how to fix it, in two or three sentences; answers how many notes it left | Together |
| Summarizer  | Summing   | Tools        | always holds      | sums up what the others said, last | changes and notes nothing; its answer is the report, short, for whoever has not seen the code | Last |

A new role is one more variant with these answers, and one more case in reading; no other role changes.

**`Condition`.** All share `lack(subject, repository, spec)`. `File` renders its template and asks the repository,
needing no spec; `Checked` and `Clean` lack `NoSpec` without one. A new one brings its own `Lack` kind.

**`Sight`** and **`Subject`** are two kinds each; each answers alone what it becomes in a text.

**`Step`.** `Alone` shows the architect's name, its state and the globs it may change; `Together` says that all
of them run at once, one agent each; `Last` says each runs when all before are done, and that its answer is the
report, given to the person as it is.

## Decided

- A definition is YAML with the fields `name`, `purpose`, `after` (a list of names, or `*`), `changes` (globs),
  `reads` (globs), `skills` (names), `task`, and `done` with `files` (paths), `checked` (rules) and `clean`
  (`true`). `name`, `purpose` and `task` must be there; an unknown field is `Unreadable`. `{subject}` may stand
  in `changes`, `reads`, `done.files` and `task`.
- One defect is given per definition, the first in the order `Architect::read` finds it.
- The role is read from the definition: after `*` is a `Summarizer`; else changing nothing is a `Reviewer`; else
  given `reads`, even empty, is a `BlindAuthor`; else an `Author`. What does not fit is a `Contradiction`: one
  after `*` that changes, reads or says when it is done; one that changes nothing and reads or says when it is
  done; `*` among names.
- A glob is none when it is empty or not well formed, judged as written with `{subject}` as one segment; a glob
  that matches no file yet is a glob. `done.files` are paths, and one is there when it is a file.
- Skills of a spec's architect are read only beside the directory that holds its file; the program's skills are
  not borrowed. The program's own definitions are shown valid by its tests: they are never refused.
- Two of the spec's architects with one name: the second is refused as `Taken`.
- The spec is the one found from the directory the question is asked in, so that the three questions always
  speak of one team; the subject of `architect` is a path from the root, judged under that spec. A subject
  outside the repository has no code in it.
- Of several circles, the first met walking in given order is said, all its edges.
- A writer that waits on a reviewer is placed before it all the same: a reviewer always holds, so the wait is
  kept. A writer or a reviewer that waits on a summarizer is a circle, as the summarizer waits on it. Reviewers
  that wait on each other are in that order in the roster, and run together in the plan: each always holds.
- Being told waits on `awaited`: for a summarizer, every one not after `*`. Other summarizers always hold, so
  waiting on them would refuse nothing more.
- Being told stops at the first one awaited, in team order, that does not hold, and says all its lacks.
- Being told forgets the architect's notes for every role; one that notes nothing has none to forget.
- The list and the plan judge as `Whole`, and the plan's globs are rendered with it.
- When the spec is absent, `running()` and `accepted()` are not asked and their lines are left out; the line of
  the rules that run programs is left out when there are none.
