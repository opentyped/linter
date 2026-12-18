# The architects: concepts

A team of architects, each a definition read from a file or carried by the program; their order; whether the work
of each holds; and what is asked of them: the roster, the plan, the brief, and the team's names in order for the
notes. Nothing here runs an agent.

## 1. The concepts

### Values

- **`architect::Name`**: what an architect is called. It alone says who is meant, in `after`, in a refusal and on a
  note.
- **`repository::Path`**: a place in the repository, counted from its root, held without a trailing `/`; the root
  is `.`. Asked: `parent()`, `join(text)`.
- **`spec::Rule`**: the name of a rule of the spec.
- **`architect::Skill`**: a named text an architect is given whole. `Skill::read(name, text) -> Skill | NoSkill`.
- **`Subject`**: what is judged: `Directory(Path)` or `Whole`. It alone answers what `{subject}` becomes:
  `fill(text)`, where `{subject}/` is `dir/` or nothing, and a lone `{subject}` is `dir` or `.`.
  `Subject::of(Path?)`: none, or the root, is `Whole`.
- **`architect::Template`**: a text of an architect's file in which `{subject}` may stand. Asked
  `render(Subject) -> text`, asking the subject, and `is_blank()`.
- **`architect::Glob`**: a pattern of paths, a template that is one, judged as written with `{subject}` as one
  segment: `Glob::try_from(Template) -> Glob | error`. Asked `render(Subject)`. **`architect::Globs`** is the list
  of them, as a file lists them: `Globs::try_from([Template]) -> Globs | BadGlob`; `render(Subject)` gives each in
  backticks, and shown as it is they are as written.

### From outside

Three things this package asks and never makes, each in a file of its own, each over another crate.

- **`Repository`**: the files of the repository. `Repository::of(directory)`, `root()`, `has(Path)`: whether
  something is there.
- **`Index`**: what the indexing knows of the files. `Index::open(directory, cache)`; `has_code(Path)`: whether
  files of a language that are no tests are under it; `forget(Name, Subject)`: removes the notes that author signed
  on the code of the subject, tests aside, and all of them for `Whole`.
- **`Spec`**: the arch.spec in force. `Spec::find(directory, cache) -> Spec | none | error`, there or above.
  `architects() -> [Path]`; `read(Path) -> text`, from its root; `skill(Path, name) -> text`, the skill of the
  architect whose file is at that path, in `skills` beside the directory of it; `checks(Rule)`; `running() ->
  [Rule]`, those that run programs; `problems() -> count | why`, what `check` finds without the rules that run
  programs, accepted ones not counted, and one more when the spec is not as `linter fmt` writes it, judged once;
  `accepted() -> count`, problems accepted and still there.

### Being done

Of one architect, so in `architect`.

- **`Lack`**: one thing still missing for an architect's work to hold, said in one line. Kinds: `NoFile(Path)`
  "there is no `p`", `Unchecked(Rule)` "nothing is checked with `r`", `Found(count)` "`check` finds 3", `NoSpec`
  "there is no arch.spec", and `Failed(why)`, when `check` cannot tell, said as it is (as "there is no arch.lock:
  run `linter lock`").
- **`Condition`**: one thing an architect says of being done. Kinds: `File(Template)`, `Checked(Rule)`, `Clean`.
  It alone answers `lack(Subject, Repository, Spec?) -> Lack | none`.
- **`Conditions`**: the list of them, read from the `done` section of a file (`files`, `rules`, `clean`) in that
  order. Asked `is_empty()` and `status(Subject, Repository, Spec?) -> Status`.
- **`Status`**: whether an architect's work holds: `Holds` or `ToDo([Lack])`, the lacks in the order of its
  conditions, `NoSpec` once, where it first comes. Made from the lacks; asked `lacks()`.

### Refusal

- **`architect::Defect`**: why one definition is refused: `Unreadable(error)` (no such file, not YAML, a field
  unknown or missing); `Idle(Name)` "has nothing to do"; `BadGlob(error)`, the error of the glob as the glob
  library says it; `NoSkill(name, error)` "the skill `naming`", the file that is not there under it;
  `Contradiction(Name, Clash)`; `NotDone(Name)` "changes files, and does not say when it is done"; `Taken(Name)`
  "another architect of the spec is called `x`".
- **`architect::Clash`**: what does not fit together in one definition, named for the two things: `AllAndNamed`
  (`*` among names), `AllAndAuthor` (after `*`, and files it writes or reads, or when it is done),
  `AuthorWithoutWrites` (no file written, and files it reads, or when it is done).
- **`Refusal`**: why a question has no answer. Kinds: `Invalid(Path, Defect)`, the defect under the path; `Unknown
  { who, after }` "`c` comes after `lost`, and no architect is called so"; `Circle([(Name, Name)])` "`a` after
  `b`, and `b` after `a`"; `NoCode(Path)` "there is no code in `docs`"; `Nobody(Name)` "no architect is called
  `x`"; `NotYet(Name, [Lack])` "`requirements` comes first: there is no …". A spec that does not read refuses with
  its own error.

### The architect

- **`Phase`**: the part of the team's work an architect takes, in this order: `Writing`, `Reviewing`, `Summing`.
- **`After`**: whom an architect comes after: `Named([Name])` or `All` (`*`). `After::read(Name, [Name])`.
  Asked `names()`, and `phrase()`: "after a, b", or nothing for `Named([])`.
- **`Sight`**: how an architect sees the code: `Tools` (every tool of the MCP server, the root as their
  directory) or `Files(Globs)` (those, nothing else, no tool). Asked `describe(Subject, root)`.
- **`Role`**: the kind of work an architect does; the one place where architects differ (section 5). `Author {
  writes, done }`, `BlindAuthor { writes, reads, done }`, `Reviewer`, `Summarizer`; `writes` and `reads` are
  `Globs`, `done` is `Conditions`. Asked: `phase()`, `sight()`, `writes() -> Globs | none`, `status(Subject,
  Repository, Spec?) -> Status`, `state(Status) -> text`, `ending(Name, Subject) -> text`.
- **`architect::File`**: an architect's file as it is written: `name`, `about`, `after`, `writes`, `reads`,
  `skills`, `done`, `brief`. Read from text, it refuses what it can tell alone: not readable, `NotDone`, `Idle`.
- **`Architect`** (entity, identity `Name`): one member of the team. Holds name, `about` (what it is for), `After`,
  `Role`, task (`Template`), skills (`[Skill]`, in its order). What it is asked of its work it asks its role.
  `Architect::read(text, skill: name -> text | error) -> Architect | Defect`.

### The team

- **`builtin`**: the team that comes with the program, from `domain/architects/team` and `domain/architects/skills`,
  written in the program and read with `Architect::read` as the spec's are. `builtin::architects() -> [Architect]`.
- **`Team`** (collection of `Architect`, in order): the architects who judge, in their order. Alone answers the
  order, and how it is made of a spec. `Team::open(directory, cache)` finds the spec and asks `Team::of(Spec?) ->
  Team | Refusal`: the spec's architects, each read from its file with its skills (`Invalid`, `Taken`), then the
  program's, assembled. Asked `get(Name) -> Architect | Nobody`; `find_before(Architect) -> [Architect]`, in team
  order: those it names, and for `All` every one not after `*`; `find_by_phase(Phase) -> [Architect]`; `iter()`,
  and walked as a list; `names() -> [Name]`.

### The answers

- **`Roster`**: the team listed with whose work holds, the rules it does not ask about, the accepted count.
  `Roster::of(Team, Repository, Spec?)`.
- **`Plan`** (list of `plan::Step`): the steps in which one's own agents do the team's work. `Step` is
  `Alone(Architect, Status, Globs)`, `Together([Architect])` or `Last(Architect)`; empty ones are left out;
  numbered when shown. `Plan::of(Team, Repository, Spec?)`.
- **`Brief`**: all one architect is told, in parts: `{ architect, subject, status, root }`, shown.

### Questions

- **`Question`**: one thing the program can be asked: `Architects`, `Plan`, `Architect { name, subject? }`. Each has
  its description, written once and given as is to the MCP server and to the command line, under the same name:
  the tools and the commands are `architects`, `plan` and `architect`. Asked `answer(directory, cache) -> text`:
  `directory` is where it is asked: the one the command line runs in, or the one an MCP tool is given. The names
  in order, for the program that shows notes, are the team's: `Team::open(directory, cache).names()`.

## 2. How the smaller make the larger

```
Question ─┬ Roster, Plan ─ Step, Brief ─ Team ─┬ Architect ─┬ Name, After ─ Name
          │                                    │            ├ Role ─┬ Phase, Sight ─ Globs ─ Glob ─ Template ─ Subject ─ Path
          │                                    │            │       ├ Status ─ Lack ─ Path, Rule
          │                                    │            │       └ Conditions ─ Condition ─ Template, Rule, Lack
          │                                    │            ├ File ─ Conditions, Template, Name
          │                                    │            └ Skill
          │                                    └ builtin ─ Architect
          └ Refusal ─ Defect ─ Clash, Name; Lack, Path
            Repository, Index, Spec (outside)
```

## 3. The order

What each needs:

| Concept    | Needs                                                            |
|------------|------------------------------------------------------------------|
| Path, Name, Rule, Phase | nothing                                             |
| Subject    | Path                                                             |
| Template   | Subject                                                          |
| Glob, Globs | Template, Subject, Defect                                       |
| Repository, Index, Spec | Path, Name, Subject, Rule                           |
| Lack       | Path, Rule                                                       |
| Condition, Conditions | Template, Rule, Lack, Status, Subject, Repository, Spec |
| Status     | Lack                                                             |
| Clash      | nothing                                                          |
| Defect     | Name, Clash                                                      |
| Skill      | Defect                                                           |
| Refusal    | Defect, Lack, Name, Path                                         |
| After      | Name, Defect, Clash                                              |
| Sight      | Globs, Subject                                                   |
| Role       | After, Globs, Conditions, Status, Phase, Sight, Subject, Repository, Spec |
| File       | Name, Template, Conditions, Defect                               |
| Architect  | File, Name, After, Role, Template, Skill, Globs, Defect          |
| builtin    | Architect, Refusal                                               |
| Team       | Architect, builtin, Spec, Phase, Name, Refusal                   |
| Roster, Plan, Step | Team, Architect, Status, Globs, Phase, Repository, Spec  |
| Brief      | Architect, Subject, Status, Sight, Phase                         |
| Question   | all of the above                                                 |

| Layer | Concepts                                                    | Module                                   |
|-------|-------------------------------------------------------------|------------------------------------------|
| 0     | Path, Rule, Name, Subject, Phase                            | `repository/path`, `spec/rule`, `architect/name`, `subject`, `architect/phase` |
| 1     | Repository, Index, Spec                                     | `repository`, `index`, `spec`            |
| 2     | Template, Lack, Status, Condition, Conditions               | `architect/…`                            |
| 3     | Clash, Defect, Skill, Glob, Globs; Refusal                  | `architect/…`; `refusal`                 |
| 4     | After, Sight, Role, File, Architect                         | `architect`, `architect/…`               |
| 5     | builtin; Team                                               | `builtin`, `team`                        |
| 6     | Roster, Plan, Step, Brief                                   | `roster`, `plan`, `plan/step`, `brief`   |
| 7     | Question                                                    | `question`                               |

No circle: each needs only those below it. `architect/` holds all that is of one architect, so a path says it:
`architect::Name`, `architect::Defect`; what is of the repository or of the spec is under them:
`repository::Path`, `spec::Rule`. `Condition` asks `Spec` and `Repository`, never an architect. `Status` is a value
of lacks and judges nothing: the architect's role makes it, and the answers ask each architect; the team never
judges. `Refusal` names a `Name` and a `Lack`, never an `Architect`, so reading one can be refused.
`Architect::read` gives a `Defect`, not a refusal: the file it came from is the team's to add. `Architect` does not
know `Team`: whom it comes after is names. `Team` knows `builtin` and `Spec`, as it is made of them; `builtin` does
not know `Team`. `Roster`, `Plan` and `Brief` do not know each other. Nothing knows the questions.

## 4. The main flows

```
File::from_str(text):
  fields = YAML of text                       # not YAML, a field unknown, or no name, about or brief: Unreadable
  if writes given and done empty: NotDone
  if brief is blank: Idle

Architect::read(text, skill):
  file = File::from_str(text)
  writes, reads = Globs::try_from(each)                 # the first that is no glob: BadGlob
  skills = each name: Skill::read(name, skill)          # not there: NoSkill(name, why)
  after = After::read(name, after): missing: Named([]); "*": All; names: Named(names)   # "*" among names: AllAndNamed
  role  = Role::read(name, after, writes, reads, done):
          after All:             nothing else said: Summarizer; else AllAndAuthor
          nothing else said:     Reviewer
          writes empty:          AuthorWithoutWrites
          reads empty:           Author { writes, done }
          else:                  BlindAuthor { writes, reads, done }
  Architect { name, about, after, role, task, skills }

Team::open(directory, cache):
  Team::of(Spec::find(directory, cache))       # the spec does not read: refused with its error

Team::of(spec?):
  named = []
  each path p of spec.architects():
    text = spec.read(p)                        # not read: Invalid(p, Unreadable(why))
    a = Architect::read(text, name -> spec.skill(p, name))   # Defect d: Invalid(p, d)
    if named has a.name: Invalid(p, Taken(a.name))
    named += a
  assemble(named, builtin::architects())

Team::assemble(named, builtin):
  given = named ++ (builtin without those whose name the spec gave)
  each a of given, each n of a.after.names(): if given has no n: Unknown { a.name, n }
  walk from each a of given, in order, depth first through find_before(a) in team order, never again from one
    walked before and in no circle:
    the first architect met twice on the path closes a circle: Circle(its edges, in walk order)   # a after a too
  order = each phase of Writing, Reviewing, Summing:
            again and again, take the first in given order of this phase whose named ones of this phase
            are all taken                                     # those of other phases are not looked at
  Team(order)

role.status(subject, repository, spec):
  Reviewer, Summarizer: Holds
  Author, BlindAuthor: done.status(...): each c: c.lack(...), NoSpec kept once; Holds when none, else ToDo(lacks)

condition.lack(subject, repository, spec):
  File(t):    p = Path(t.render(subject)); repository.has(p) ? none : NoFile(p)
  Checked(r): no spec: NoSpec; spec.checks(r) ? none : Unchecked(r)
  Clean:      no spec: NoSpec; spec.problems(): 0: none; n: Found(n); why: Failed(why)

Question::answer(directory, cache):
  spec = Spec::find(directory, cache); team = Team::of(spec); repository = Repository::of(directory)
  Architects: Roster::of(team, repository, spec)
  Plan:       Plan::of(team, repository, spec)
  Architect { name, subject }:
    index = Index::open(directory, cache)
    subject = Subject::of(subject?)              # Directory(p) and not index.has_code(p): NoCode(p)
    a = team.get(name)                           # Nobody(name)
    each b of team.find_before(a), in team order:
      if b.role.status(subject, …) is ToDo(lacks): NotYet(b.name, lacks)   # the first only
    brief = Brief { a, subject, a.role.status(subject, …), repository.root() }
    index.forget(a.name, subject)
    brief

Roster::of(team, repository, spec):
  each a of team: s = a.role.status(Whole, repository, spec)
    line "{a.name} ({a.role.state(s)}{", " + a.after.phrase() when there is one}): {a.about}"
    each lack of s: one line, indented
  with a spec: running = spec.running(); when some: "not asked, as they run programs: a, b; `linter check`
    does"; n = spec.accepted(); when n > 0: "n problems are accepted in arch/arch.accepted, and still there"

Plan::of(team, repository, spec):
  each a of team with a.role.writes() = w: Alone(a, a.role.status(Whole, …), w)
  Together(team.find_by_phase(Reviewing)) unless empty; Last(a) for each of team.find_by_phase(Summing); number

Brief, shown:
  who:     "# name", about, task.render(subject)
  sight:   a.role.sight().describe(subject, root)
  subject: Directory(p): "Your subject is what is in `p`: judge that." and, for Tools, that it may look anywhere
           else; Whole: left out
  ending:  a.role.ending(a.name, subject)
  status:  ToDo(lacks): the lacks; Holds of a writer: "done as far as the linter can tell: look whether it still is
           right"; Holds of one that changes nothing: left out
  skills:  each skill of a, whole, in its order
```

## 5. Where the cases differ

**`Role`.** All share name, about, after, task, skills. Each says, in its own place: its phase, its sight, its
status, its state in the roster, its ending, its step.

| Role        | Phase     | Sight        | Status            | Roster state                       | Ending                                                     | Step     |
|-------------|-----------|--------------|-------------------|------------------------------------|------------------------------------------------------------|----------|
| Author      | Writing   | Tools        | of its `done`     | holds / to do                      | may change only its own, named; the rest is a proposal; takes what is easiest to undo where it would ask, and says so; answers what it changed, line by line, what it would have asked, and whether `check` is clean | Alone |
| BlindAuthor | Writing   | Files(reads) | of its `done`     | holds / to do                      | writes only its own, named; decides where it would ask; answers what it wrote | Alone |
| Reviewer    | Reviewing | Tools        | always holds      | says what is wrong                 | changes nothing; notes with `note`, signed by its name, on the very thing it is about, what is wrong, why it matters and how to fix it, in two or three sentences; answers how many notes it left | Together |
| Summarizer  | Summing   | Tools        | always holds      | sums up what the others said, last | changes and notes nothing; its answer is the report, short, for whoever has not seen the code | Last |

A new role is one more variant with these answers, and one more case in reading; no other role changes.

**`Condition`.** All share `lack(subject, repository, spec)`. `File` renders its template and asks the repository,
needing no spec; `Checked` and `Clean` lack `NoSpec` without one. A new one brings its own `Lack` kind.

**`Sight`** and **`Subject`** are two kinds each; each answers alone what it becomes in a text.

**`Step`.** `Alone` shows the architect's name, its state and the globs it may change, as written; `Together`
says that all of them run at once, one agent each; `Last` says each runs when all before are done, and that its
answer is the report, given to the person as it is.

## Decided

- A definition is YAML with the fields `name`, `about`, `after` (a list of names, or `*`), `writes` (globs),
  `reads` (globs), `skills` (names), `brief`, and `done` with `files` (paths), `rules` (rules) and `clean`
  (`true`). `name`, `about` and `brief` must be there; an unknown field is `Unreadable`. `{subject}` may stand in
  `writes`, `reads`, `done.files` and `brief`. The code calls what `brief` says the architect's task, as `Brief` is
  all it is told, of which that is the first part.
- One defect is given per definition, the first in this order: not readable, `NotDone`, `Idle`, `BadGlob`,
  `NoSkill`, `AllAndNamed`, then a clash of its role. So one after `*` that writes and says nothing of being done
  is `NotDone`, as it was before this design was written.
- The role is read from the definition: after `*` is a `Summarizer`; else saying nothing of writes, reads and done
  is a `Reviewer`; else given `reads`, even empty, is a `BlindAuthor`; else an `Author`. What does not fit is a
  `Contradiction`.
- A glob is none when it is empty or not well formed, judged as written with `{subject}` as one segment; a glob
  that matches no file yet is a glob. A path of `done.files` is there when anything is there, a file or a
  directory.
- Skills of a spec's architect are read only beside the directory that holds its file; the program's skills are
  not borrowed. The program's own definitions are shown valid by its tests: they are never refused.
- Two of the spec's architects with one name: the second is refused as `Taken`.
- The spec is the one found from the directory the question is asked in, so that the three questions always
  speak of one team; the subject of `architect` is a path from the root, judged under that spec. A subject
  outside the repository has no code in it.
- Of several circles, the first met walking in given order is said, all its edges. The walk does not go again from
  one it has finished: a chain of architects that each come after the two before would be walked a number of times
  that doubles with each.
- A writer that waits on a reviewer is placed before it all the same: a reviewer always holds, so the wait is
  kept. A writer or a reviewer that waits on a summarizer is a circle, as the summarizer waits on it. Reviewers
  that wait on each other are in that order in the roster, and run together in the plan: each always holds.
- Being told waits on `find_before`: for a summarizer, every one not after `*`. Other summarizers always hold, so
  waiting on them would refuse nothing more.
- Being told stops at the first one before, in team order, that does not hold, and says all its lacks.
- Being told forgets the architect's notes for every role; one that notes nothing has none to forget.
- The list and the plan judge as `Whole`. The plan shows the globs a writer may change as they are written,
  `{subject}` and all, since the plan is for every subject.
- When `check` cannot tell, the roster and the brief say why as a lack, and the question is answered; a file of
  accepted problems that does not read refuses the roster.
- When the spec is absent, `running()` and `accepted()` are not asked and their lines are left out; the line of
  the rules that run programs is left out when there are none.
- Loading is the team's: `Team::of` reads the spec's architects and the program's, so that the team and the order
  it keeps are made in one place, and the program that shows notes asks the team for its names.
