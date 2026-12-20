# The architects: concepts

A team of architects, each a definition read from a file or carried by the program; their order; whether the work
of each holds; and what is asked of them: the roster, the plan, the brief, and the team's names in order for the
notes. Nothing here runs an agent.

## 1. The concepts

### Values

- **`architect::Name`**: what an architect is called. It alone says who is meant, in `after`, in a refusal and on a
  note.
- **Path**: a place in the repository, counted from its root: the library's `RelativePathBuf`, normalized where a
  person writes it; the root is the empty path. Asked: `parent()`, `join(text)`.
- **Rule**: the name of a rule of the spec: the spec crate's `spec::Name`.
- **`architect::Skill`**: a named text an architect is given whole. `Skill::read(name, text) -> Skill | NoSkill`.
- **`Subject`**: what is judged: `Directory(Path)` or `Whole`. It alone answers what `{subject}` becomes:
  `fill(text)`, where `{subject}/` is `dir/` or nothing, and a lone `{subject}` is `dir` or `.`.
  `Subject::of(Path?, store) -> Subject | no code`: none, or the root, is `Whole`; a directory with no files of a
  language that are no tests under it, as the index's store knows them, is refused: "there is no code in `docs`".
  `code(store) -> [path]`: those files.
- **`Template`**: a text of an architect's file in which `{subject}` may stand. Asked `render(Subject) -> text`,
  asking the subject, and `is_blank()`. It is the crate's own, beside `Subject`: an architect's file and what it
  says of being done both read it, and neither module knows the other through it.
- **`architect::Glob`**: a pattern of paths, a template that is one, judged as written with `{subject}` as one
  segment: `Glob::try_from(Template) -> Glob | error`. Asked `render(Subject)`. **`architect::Globs`** is the list
  of them, as a file lists them: `Globs::try_from([Template]) -> Globs | BadGlob`; `render(Subject)` gives each in
  backticks, and shown as it is they are as written.

### From outside

Three things this package asks and does not make, each over another crate: the repository is the source crate's
own; the notes and the spec are each a file of this one.

- **`Repository`**: the files of the repository: the source crate's `source::Repository`. `open(directory)`,
  `top()`, from which a `Path` is found there or not.
- **`Notes`**: what the architects noted on the code, as the store of the index crate's `Index` keeps them; the
  question that asks for a brief opens the index. `Notes::from(store)`; `forget(Name, Subject)`: removes the notes
  that author signed on the subject's `code`, and all of them for `Whole`.
- **`Spec`**: the arch.spec in force. `Spec::find(directory, cache) -> Spec | none | error`, there or above.
  `architects() -> [Path]`; `read(Path) -> text`, from its root; `skill(Path, name) -> text`, the skill of the
  architect whose file is at that path, in `skills` beside the directory of it; `checks(Rule)`; `problems() -> count
  | why`, what `check` finds without the rules that run programs, accepted ones not counted, and one more when the
  spec is not as `linter fmt` writes it, judged once; `accepted() -> count | error`, problems accepted and still
  there. Shown, it says what it leaves to `linter check`: "not asked, as they run programs: a, b; `linter check`
  does", and nothing when no rule of it runs a program.

### The work

What an architect's work is held to, said under `done:` in its file, what of that is missing, and whether all of it
holds: the module `work`, which knows no architect.

- **`work::Lack`**: one thing still missing for an architect's work to hold, said in one line. Kinds: `NoPath(Path)`
  "there is no `p`", `Unchecked(Rule)` "nothing is checked with `r`", `Problems(count)` "`check` finds 3", `NoSpec`
  "there is no arch.spec", and `Error(why)`, when `check` cannot tell, said as it is (as "there is no arch.lock:
  run `linter lock`").
- **`work::Condition`**: one thing an architect says of being done. Kinds: `Path(Template)`, something there at
  it, a file or a directory; `Checked(Rule)`; `Clean`. It alone answers `lack(Subject, Repository, Spec?) -> Lack |
  none`.
- **`work::Conditions`**: the list of them, read from the `done` section of a file (`files`, `rules`, `clean`) in
  that order. Asked `is_empty()` and `status(Subject, Repository, Spec?) -> Status`.
- **`work::Status`**: whether an architect's work holds: `Holds` or `ToDo([Lack])`, the lacks in the order of its
  conditions, `NoSpec` once, where it first comes. Made from the lacks; asked `lacks()`.

### Refusal and flaws

- **`architect::Defect`**: why one definition is refused, its kinds in the order the first is given:
  `Unreadable(error)` (no such file, not YAML, a field unknown or missing); `NoConditions(Name)` "changes files, and
  does not say when it is done"; `NoTask(Name)` "has nothing to do"; `BadGlob(error)`, the error of the glob as the
  glob library says it; `NoSkill(name, error)` "the skill `naming`", the file that is not there under it;
  `Contradiction(Name, Contradiction)`; `Taken(Name)` "another architect of the spec is called `x`".
- **`architect::Contradiction`**: what does not fit together in one definition, named for the two things:
  `AllAndNamed` (`*` among names), `AllAndAuthor` (after `*`, and files it writes or reads, or when it is done),
  `AuthorWithoutWrites` (no file written, and files it reads, or when it is done).
- **`team::Flaw`**: why the team cannot be formed from the files of its architects. Kinds: `Invalid(Path,
  Defect)`, the defect under the path; `Unknown { who, predecessor }` "`c` comes after `lost`, and no architect is
  called so"; `Circle([(Name, Name)])` "`a` after `b`, and `b` after `a`". It is not called `Defect` too, as one
  package has one type of a name; a defect is of one definition, a flaw of the team.
- **`Refusal`**: why the brief of an architect is refused. Kinds: `Nobody(Name)` "no architect is called `x`";
  `NotYet(Name, [Lack])` "`requirements` comes first: there is no …". A subject with no code is refused by
  `Subject::of`; a spec that does not read, or a team with a flaw, refuses every question with its own error.

### The architect

- **`Phase`**: the part of the team's work an architect takes, in the order they are declared, as strum's `EnumIter`
  gives them: `Writing`, `Reviewing`, `Summing`.
- **`Predecessors`**: those an architect comes after: `Named([Name])` or `All` (`*`), read from `after:`.
  `Predecessors::read(Name, [Name])`. Asked `names()`, and `phrase()`: "after a, b", or nothing for `Named([])`.
- **`Sight`**: how an architect sees the code: `Tools` (every tool of the MCP server, the root as their
  directory) or `Files(Globs)` (those, nothing else, no tool). A value: the brief says what each means.
- **`Role`**: the kind of work an architect does; the one place where architects differ (section 5). `Author {
  writes, done }`, `BlindAuthor { writes, reads, done }`, `Reviewer`, `Summarizer`; `writes` and `reads` are
  `Globs`, `done` is `Conditions`. Asked: `phase()`, `sight()`, `writes() -> Globs | none`, `status(Subject,
  Repository, Spec?) -> Status`, `phrase(Status) -> text`, what the roster and the plan say of its work, as
  `Predecessors::phrase` is what they say of whom it comes after.
- **`architect::File`**: an architect's file as it is written: `name`, `about`, `after`, `writes`, `reads`,
  `skills`, `done`, and `task`, written `brief:`. Read from text, it refuses what it can tell alone: not readable,
  `NoConditions`, `NoTask`.
- **`Architect`** (entity, identity `Name`): one member of the team. Holds name, `about` (what it is for),
  `Predecessors`, `Role`, task (`Template`), skills (`[Skill]`, in its order). What it is asked of its work it asks
  its role.
  `Architect::read(text, skill: name -> text | error) -> Architect | Defect`.

### The team

- **`team::builtin`**: the team that comes with the program, from `domain/architects/team` and
  `domain/architects/skills`, written in the program and read with `Architect::read` as the spec's are.
  `builtin::architects() -> [Architect] | Flaw`.
- **`Team`** (collection of `Architect`, in order): the architects who judge, in their order. Alone answers the
  order, and how it is made of a spec. `Team::open(directory, cache)` finds the spec and asks `Team::of(Spec?) ->
  Team | Flaw`: the spec's architects, each read from its file with its skills (`Invalid`, `Taken`), then the
  program's, assembled. Asked `get(Name) -> Architect | Nobody`; `find_before(Architect) -> [Architect]`, in team
  order: those it names, and for `All` every one not after `*`; `find_by_phase(Phase) -> [Architect]`; `iter()`,
  and walked as a list; `names() -> [Name]`.

### The answers

- **`Roster`**: the team listed with whose work holds, then the spec as it shows itself, then the accepted count.
  `Roster::of(Team, Repository, Spec?) -> Roster | error`, when what is accepted does not read.
- **`Plan`** (list of `Step`, in `plan.rs`): the steps in which one's own agents do the team's work. A `Step` is named for
  its phase: `Writing(Architect, Status, Globs)`, `Reviewing([Architect])` or `Summing(Architect)`; empty ones are
  left out; numbered when shown. `Plan::of(Team, Repository, Spec?)`.
- **`Brief`**: all one architect is told: `{ architect, subject, status, root }`. `Brief::of(Team, Name, Subject,
  Repository, Spec?) -> Brief | Nobody | NotYet`. Every sentence of it is written in brief.rs, one part each:
  `heading`, `sight`, `scope`, `ending`, `missing`, then the skills; shown, they are joined.

### Questions

- **`Question`**: one thing the program can be asked: `Architects`, `Plan`, `Architect { name, subject? }`. Each has
  its description, written once and given as is to the MCP server and to the command line, under the same name:
  the tools and the commands are `architects`, `plan` and `architect`. Asked `answer(directory, cache) -> text`:
  `directory` is where it is asked: the one the command line runs in, or the one an MCP tool is given. The names
  in order, for the program that shows notes, are the team's: `Team::open(directory, cache).names()`. The command
  line is `architect architects`, `architect plan`, `architect architect <name> [--subject <dir>]`.

## 2. How the smaller make the larger

```
Question ─┬ Roster, Plan ─ Step, Brief ─ Team ─┬ Architect ─┬ Name, Predecessors ─ Name
          │                                    │            ├ Role ─┬ Phase, Sight ─ Globs ─ Glob ─ Template ─ Subject ─ Path
          │                                    │            │       ├ work::Status ─ work::Lack ─ Path, Rule
          │                                    │            │       └ work::Conditions ─ work::Condition ─ Template, Rule, Lack
          │                                    │            ├ File ─ Conditions, Template, Name
          │                                    │            └ Skill
          │                                    ├ builtin ─ Architect, Flaw
          │                                    └ Flaw ─ Defect ─ Contradiction, Name; Path
          ├ Subject ─ Path; Notes ─ Subject, Name
          └ Refusal ─ Name, Lack
            Repository, Spec (outside)
```

## 3. The order

What each needs:

| Concept    | Needs                                                            |
|------------|------------------------------------------------------------------|
| Path, Name, Rule, Phase | nothing                                             |
| Subject    | Path, the index's store                                          |
| Template   | Subject                                                          |
| Repository, Spec | Path, Rule                                                 |
| Lack       | Path, Rule                                                       |
| Condition, Conditions | Template, Rule, Lack, Status, Subject, Repository, Spec |
| Status     | Lack                                                             |
| Contradiction | nothing                                                       |
| Defect     | Name, Contradiction                                              |
| Glob, Globs | Template, Subject, Defect                                       |
| Skill      | Defect                                                           |
| Flaw       | Defect, Name, Path                                               |
| Refusal    | Lack, Name                                                       |
| Notes      | Name, Subject                                                    |
| Predecessors | Name, Defect, Contradiction                                    |
| Sight      | Globs                                                            |
| Role       | Predecessors, Globs, Conditions, Status, Phase, Sight, Subject, Repository, Spec |
| File       | Name, Template, Conditions, Defect                               |
| Architect  | File, Name, Predecessors, Role, Template, Skill, Globs, Defect   |
| builtin    | Architect, Defect, Flaw                                          |
| Team       | Architect, builtin, Flaw, Spec, Phase, Name, Defect, Refusal     |
| Roster, Plan, Step | Team, Architect, Status, Globs, Phase, Repository, Spec  |
| Brief      | Team, Architect, Name, Role, Sight, Phase, Subject, Status, Refusal, Repository, Spec |
| Question   | all of the above                                                 |

| Layer | Concepts                                                    | Module                                   |
|-------|-------------------------------------------------------------|------------------------------------------|
| 0     | Name, Subject, Phase; Template                               | `architect/name`, `subject`, `architect/phase`; `template` |
| 1     | Spec                                                        | `spec`                                   |
| 2     | Lack, Status, Condition, Conditions                         | `work`, `work/…`                         |
| 3     | Contradiction, Defect, Skill, Glob, Globs; Flaw; Refusal; Notes | `architect/…`; `team/flaw`; `refusal`; `notes` |
| 4     | Predecessors, Sight, Role, File, Architect                  | `architect`, `architect/…`               |
| 5     | builtin; Team                                               | `team/builtin`, `team`                   |
| 6     | Roster, Plan, Step, Brief                                   | `roster`, `plan`, `brief`                |
| 7     | Question                                                    | `question`                               |

No circle: each needs only those below it, and so does each module, a file and the directory of its name counted as one.
`architect/` holds all that is of one architect, so a path says it: `architect::Name`, `architect::Defect`; what is of
the repository or of the spec is the crates' that know them: `RelativePathBuf`, `spec::Name`; an architect's work, what it is held to
and whether it holds, is `work/`, which `architect` uses and which knows no architect, so `Template`, which both read,
is at the top beside `Subject`: under `architect/` it would make `architect` and `work` use each other. `Condition` asks
`Spec` and `Repository`, never an architect. `Subject` refuses a directory with no code with an error of its own, said
as it is, and not with a `Refusal`: a refusal names the `Lack`s of `work`, which renders templates for a subject, so
`subject` and `work` would use each other. `Notes` knows `Subject` and `Name` to forget what one noted there, and is a
module of its own at the top. `Refusal` is at the top
too, and not under `brief/`, though only a brief is refused with it: `Team::get` refuses a name nobody has with it, and
`Brief` knows `Team`, so `brief` and `team` would use each other. `Status` is a value of lacks and judges nothing: the
architect's role makes it, and the answers ask each architect; the team never judges. `Flaw` and `Refusal` name a
`Name`, never an `Architect`, so reading one can be refused. `Architect::read` gives a `Defect`, not a flaw: the file it
came from is the team's to add. `Architect` does not know `Team`: whom it comes after is names. `Team` knows `builtin`
and `Spec`, as it is made of them; `builtin` knows `Flaw`, as both are under `team/`, and not `Team`. Nothing outside
`team/` knows a `Flaw` but the questions, which give it as it is. `Roster`, `Plan` and `Brief` do not know each other.
Nothing knows the questions.

## 4. The main flows

```
File::from_str(text):
  fields = YAML of text                       # not YAML, a field unknown, or no name, about or brief: Unreadable
  if writes given and done empty: NoConditions
  if task is blank: NoTask

Architect::read(text, skill):
  file = File::from_str(text)
  writes, reads = Globs::try_from(each)                 # the first that is no glob: BadGlob
  skills = each name: Skill::read(name, skill)          # not there: NoSkill(name, why)
  predecessors = Predecessors::read(name, after): missing: Named([]); "*": All; names: Named(names)
                                                        # "*" among names: AllAndNamed
                                                        # each Contradiction is Defect::Contradiction(name, it)
  role  = Role::read(name, predecessors, writes, reads, done):
          predecessors All:      nothing else said: Summarizer; else AllAndAuthor
          nothing else said:     Reviewer
          writes empty:          AuthorWithoutWrites
          reads empty:           Author { writes, done }
          else:                  BlindAuthor { writes, reads, done }
  Architect { name, about, predecessors, role, task, skills }

Team::open(directory, cache):
  Team::of(Spec::find(directory, cache))       # the spec does not read: refused with its error

Team::of(spec?):                               # each refusal here is a Flaw
  named = []
  each path p of spec.architects():
    text = spec.read(p)                        # not read: Invalid(p, Unreadable(why))
    a = Architect::read(text, name -> spec.skill(p, name))   # Defect d: Invalid(p, d)
    if named has a.name: Invalid(p, Taken(a.name))
    named += a
  assemble(named, builtin::architects())

Team::assemble(named, builtin):
  given = named ++ (builtin without those whose name the spec gave)
  each a of given, each n of a.predecessors.names(): if given has no n: Unknown { a.name, n }
  knots = pathfinding's strongly_connected_components of given through find_before
  the first of given in a knot of several, or that waits for itself, is in a circle:
    Circle(the edges of bfs_loop from it through find_before, the shortest way back)          # a after a too
  order = each phase of Writing, Reviewing, Summing:
            again and again, take the first in given order of this phase whose named ones of this phase
            are all taken                                     # those of other phases are not looked at
  Team(order)

role.status(subject, repository, spec):
  Reviewer, Summarizer: Holds
  Author, BlindAuthor: done.status(...): each c: c.lack(...), NoSpec kept once; Holds when none, else ToDo(lacks)

condition.lack(subject, repository, spec):
  Path(t):    p = Path(t.render(subject)); p is there, from repository.top() ? none : NoPath(p)
  Checked(r): no spec: NoSpec; spec.checks(r) ? none : Unchecked(r)
  Clean:      no spec: NoSpec; spec.problems(): 0: none; n: Problems(n); why: Error(why)

Question::answer(directory, cache):
  spec = Spec::find(directory, cache); team = Team::of(spec); repository = Repository::open(directory)
  Architects: Roster::of(team, repository, spec)
  Plan:       Plan::of(team, repository, spec)
  Architect { name, subject }:
    index = index::Index::open(directory, cache)
    subject = Subject::of(subject?, index.store())   # Directory(p) with no code under it: "there is no code in `p`"
    brief = Brief::of(team, name, subject, repository, spec)
    Notes::from(index.store()).forget(name, subject)
    brief

Brief::of(team, name, subject, repository, spec):
  a = team.get(name)                             # Nobody(name)
  each b of team.find_before(a), in team order:
    if b.role.status(subject, …) is ToDo(lacks): NotYet(b.name, lacks)     # the first only
  Brief { a, subject, a.role.status(subject, …), repository.root() }

Roster::of(team, repository, spec):
  each a of team: s = a.role.status(Whole, repository, spec)
    line "{a.name} ({a.role.phrase(s)}{", " + a.predecessors.phrase() when there is one}): {a.about}"
    each lack of s: one line, indented
  with a spec: the spec, shown, when it says anything; n = spec.accepted(); when n > 0: "n problems are accepted in
    arch/arch.accepted, and still there"

Plan::of(team, repository, spec):
  each a of team with a.role.writes() = w: Writing(a, a.role.status(Whole, …), w)
  Reviewing(team.find_by_phase(Reviewing)) unless empty; Summing(a) for each of team.find_by_phase(Summing); number

Brief, shown, each part written in brief.rs:
  heading: "# name", about, task.render(subject)
  sight:   by a.role.sight(): Tools: the root, and the tools of the MCP server, all of them; Files(reads): reads
           rendered for the subject, and nothing else, no tool
  scope:   Directory(p): "Your subject is what is in `p`: judge that." and, for Tools, that it may look anywhere
           else; Whole: left out
  ending:  by a.role: what it may change or write, or that it changes nothing, and what its answer is (section 5)
  missing: ToDo(lacks): the lacks; Holds of a writer: "done as far as the linter can tell: look whether it still is
           right"; Holds of one that changes nothing: left out
  skills:  each skill of a, whole, in its order
```

## 5. Where the cases differ

**`Role`.** All share name, about, after, task, skills. Each says, in its own place: its phase, its sight, its
status, its phrase in the roster and the plan; the brief says its ending, matching on it; the plan gives it its step.

| Role        | Phase     | Sight        | Status            | Phrase                             | Ending                                                     | Step     |
|-------------|-----------|--------------|-------------------|------------------------------------|------------------------------------------------------------|----------|
| Author      | Writing   | Tools        | of its `done`     | holds / to do                      | may change only its own, named; the rest is a proposal; takes what is easiest to undo where it would ask, and says so; answers what it changed, line by line, what it would have asked, and whether `check` is clean | Writing |
| BlindAuthor | Writing   | Files(reads) | of its `done`     | holds / to do                      | writes only its own, named; decides where it would ask; answers what it wrote | Writing |
| Reviewer    | Reviewing | Tools        | always holds      | says what is wrong                 | changes nothing; notes with `note`, signed by its name, on the very thing it is about, what is wrong, why it matters and how to fix it, in two or three sentences; answers how many notes it left | Reviewing |
| Summarizer  | Summing   | Tools        | always holds      | sums up what the others said, last | changes and notes nothing; its answer is the report, short, for whoever has not seen the code | Summing |

A new role is one more variant with these answers, one more case in reading, and one more ending in the brief; no
other role changes.

**`Condition`.** All share `lack(subject, repository, spec)`. `Path` renders its template and asks the repository,
needing no spec; `Checked` and `Clean` lack `NoSpec` without one. A new one brings its own `Lack` kind.

**`Subject`** is two kinds, and answers alone what `{subject}` becomes in a text. **`Sight`** is two kinds, and
the brief says what each means, in its sight and its scope.

**`Step`.** `Writing` shows the architect's name, its phrase and the globs it may change, as written; `Reviewing`
says that all of them run at once, one agent each; `Summing` says each runs when all before are done, and that its
answer is the report, given to the person as it is.

## Decided

- A definition is YAML with the fields `name`, `about`, `after` (a list of names, or `*`), `writes` (globs),
  `reads` (globs), `skills` (names), `brief`, and `done` with `files` (paths), `rules` (rules) and `clean`
  (`true`). `name`, `about` and `brief` must be there; an unknown field is `Unreadable`. `{subject}` may stand in
  `writes`, `reads`, `done.files` and `brief`. The code calls what `brief` says the architect's task, as `Brief` is
  all it is told, of which that is the first part; the key stays `brief:` as the definitions are written.
- One defect is given per definition, the first in this order: not readable, `NoConditions`, `NoTask`, `BadGlob`,
  `NoSkill`, `AllAndNamed`, then a contradiction of its role. So one after `*` that writes and says nothing of
  being done is `NoConditions`, as it was before this design was written; that is why `File` refuses it, and not
  `Role::read` with the contradictions.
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
- Of several circles, one through the first in given order that is in any is said, all its edges: the shortest
  back to it, which may be another of its knot than a walk would meet first, and is as true. The knots are found
  by pathfinding, each architect once: a chain of architects that each come after the two before is not walked a
  number of times that doubles with each. A name nobody has is looked for first, one architect at a time, the first of its names
  that nobody has.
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
- When the spec is absent, it is not shown and `accepted()` is not asked; the line of the rules that run programs is
  left out when there are none.
- The spec shows the rules it leaves to `linter check`, and the roster does not say them. The count of what is
  accepted stays the roster's: reading it can fail and then refuses the roster, which a `Display` cannot do, and read
  with the spec when it is found it would refuse every question, where today only the roster is refused.
- Loading is the team's: `Team::of` reads the spec's architects and the program's, so that the team and the order
  it keeps are made in one place, and the program that shows notes asks the team for its names.
- Whether a directory has code is the index's to say, so `Subject::of` asks the index's store and refuses one with
  none; the roster and the plan take `Whole`, without the index. `Notes` forgets on the same files, `Subject::code`.
- When the brief is asked, the index is opened, then the subject is taken, then the architect is looked for: a
  subject with no code is refused before a name nobody has.
