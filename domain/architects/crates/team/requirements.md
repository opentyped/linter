# The architects: requirements

Architects are agents that each judge one thing of an architecture: one writes what a package must do, one
designs it anew, one says what is named badly, one sums all of that up for the person. This keeps the team, and
says of a repository who they are, in which order they work, whose work holds, and all that one is told when it
starts. It runs no agent: the person's own agent starts each, with what it is told here.

## What it is given

- A directory in the repository to judge. Files that must be there are looked for from the repository's root.
- The arch.spec found there or above it, if there is one: which rules it checks with, and what `check` finds.
- The index of the repository: which files are code, of a language, and which are tests; and the notes kept on
  them, each signed by who wrote it.
- The team that comes with the program, with its skills: it is part of the program, and read from nowhere.
- The architects the spec names, `architect "arch/agents/mine.yaml"`, each a path from the root. Their skills
  are beside the directory that holds them: `mine.yaml` that knows `naming` reads `arch/skills/naming.md`.
- What an architect is: its name; what it is for, in a few words; whom it comes after, by name, or `*` for all
  the others; the files it may change, as globs; the files it may read, and nothing else; its skills, by name;
  what it is to do; and when it is done, said by some of: files that are there, rules the spec checks with,
  `check` finding nothing. `{subject}` may stand in what it changes, reads, must have there, and is to do.

## What it gives back

Three questions, each a tool of the MCP server, described there as here and taking what is said here, and the
same from the command line. And the team in its order, so that what each noted can be shown under its name.

1. **architects**: one line each, in order, `blindesign (to do, after requirements): what it is for`, and
   under it one indented line for each thing still missing. The state is "holds" or "to do" for one that
   changes files, "says what is wrong" for one that notes, "sums up what the others said, last" for one after
   `*`. Then the rules of the spec it does not ask about, as they run programs, saying `linter check` does;
   then how many problems are accepted and still there, when there are any.
2. **plan**: how to have the team judge the repository with agents of one's own, in numbered steps, each done
   before the next begins: each architect that changes files a step of its own, with its state and what it may
   change; then all that note, at once, one agent each; then each that sums up, when all of those are done, whose
   answer is the report, given to the person as it is. A step with nobody in it is left out.
3. **architect**, by name, and of a directory if one is given: all that one is told, to give to an agent.

## The rules it keeps

**Who is in the team.** The spec's architects first, as it names them, then those that come with the program.
One the spec names replaces the one that comes with the program of the same name. An architect is refused, with
the file it is in, and with it every question, when: it changes files and does not say when it is done; it has
nothing to do; a glob of it is none; a skill it names is not there. A spec that cannot be read refuses every
question; without a spec, the team is the one that comes with the program.

**The order.** Each comes after those it names. One after `*` comes after all others that are not, and sums them
up. A name nobody has is refused: "`c` comes after `lost`, and no architect is called so". Waiting in a circle
is refused, naming all of them: `a` after `b`, and `b` after `a`. Then: those that change files first, those
that note next, those that sum up last; within each, as they wait, and otherwise as the team was given.

**Whose work holds.** One holds when all it says of being done is so, judged when it is asked; what is not is
said, one line each: "there is no docs/requirements.md", "nothing is checked with `names`", "`check` finds 3",
"there is no arch.spec". Being done only of files needs no spec. Whether `check` finds nothing is judged without
the rules that run programs; accepted problems are not counted; a spec not written as `linter fmt` writes it is
one. One that changes nothing never lacks anything, and holds nobody up.

**The subject.** Given a directory, `{subject}` is it: of `domain/indexing/crates/graph`,
`{subject}/requirements.md` is `domain/indexing/crates/graph/requirements.md`; `graph/` is `graph`. Without
one, it is all of the code: `{subject}/requirements.md` is `requirements.md`, and a lone `{subject}` is `.`. A
directory with no code in it, tests and files of no language aside, is refused: "there is no code in `docs`".
The list and the plan judge whose work holds as without a subject.

**Being told.** An architect is refused while one before it does not hold, judged with the same subject: those it
names, and for one after `*` all the others: "`requirements` comes first: there is no
domain/indexing/crates/graph/requirements.md". A
name nobody has is refused: "no architect is called `x`". Once told, it looks anew: of what it noted before, by
its name, what is on the code of its subject, tests aside, is forgotten, and without a subject all of it. What
others noted stays. What it is told, in this order:

- its name, what it is for, and what it is to do;
- how it sees the code: with all the tools of the MCP server, given the root as their directory; or, for one that
  reads only some files, those and nothing else, with no tool, so that what it makes follows from what is asked;
- its subject, if there is one, to judge, while it may look anywhere to understand it;
- how it ends. One that sums up changes and notes nothing, and its answer is the report, short, for whoever has
  not seen the code. One that notes changes nothing, notes on the very thing it is about, signed by its name, what
  is wrong, why it matters and how to fix it, in two or three sentences, and answers how many notes it left. One
  that reads only some files writes its own, decides where it would ask, and answers what it wrote. Any other
  that changes files changes only its own, proposes the rest, takes what is easiest to undo where it would ask,
  and answers what it changed, line by line, what it would have asked, and whether `check` is clean;
- what is still missing, or, for one that changes files and lacks nothing, that it is done as far as the linter
  can tell, and to look whether it still is right;
- its skills, whole, in the order it names them.

**Not required.** Whether a path is one an architect may change: nobody asks it, and it is not enforced. Running
the agents, or choosing their model. A definition fetched from a URL: the spec's architects are read from the
repository.
