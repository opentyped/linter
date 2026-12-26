# What a repository's architecture must do

It is a repository as the linter holds it: where its spec is, what that spec is locked to and what was accepted,
how the code is read for it, and what checking it finds. It also knows the release's catalog of rules and languages,
and begins a spec where there is none. Who asks: the linter's commands (`init`, `overview`, `place`, `check`, `gaps`,
`catalog`, `describe`, `add`, `lock`, `accept`, `forget`, `fmt`, `upgrade`), the page (its map and its problems), and
the architects (the architects a spec names, the rules that run programs, how many problems are accepted).

## What it is given

- A directory, where who asks is, and the cache of what was fetched, known by its SHA-256.
- Three files it keeps, under `arch/` of the repository: `arch/arch.spec`, the spec, as text; `arch/arch.lock`, the
  SHA-256 of that text and of each module fetched by address; `arch/arch.accepted`, the problems accepted.
- From Git: the files of the repository, tracked (ignored or not) or that it would add, and which are untracked. A
  repository inside it is one entry, `inner/`.
- From the packages below: the spec read and formatted; a language's definition (its name, what it says of itself,
  the endings of its files, what marks a directory as installed, whether `api.rs` is one with `api/`); the code read
  into a graph; a rule's module, what it says of itself, and running the rules over the project.
- The release's catalog, built into the program: its version (`v0.1.4`), and of each rule or language its name, its
  subject (architecture, code, files, tool, language), what it says of itself, an example (a spec and what it
  finds), a language's definition, its address and, when who built the program built the release too, its SHA-256.
  A program built by hand has none; one is never built with a catalog of another version than its own.
- Whether rules that run programs may run: who trusts the repository says yes; otherwise nothing of it runs.

## Where it is

- The repository is the nearest directory with `arch/arch.spec`, from where who asks up to the top of the Git
  repository; in none, up to the top of the disk. There may be none: `describe` and the architects go on without.
- Who needs one and has none is told `no arch/arch.spec in <directory> or above: run the start_new or start_existing workflow to create one`.
- A spec where it was before 0.1.4, `arch.spec` beside the code, is refused: `arch.spec is in arch/ since 0.1.4:
  \`linter upgrade\` moves it`. To upgrade, the nearest such directory without `arch/arch.spec` has `arch.spec`,
  `arch.lock` and `arch.view` moved to `arch/arch.spec`, `arch/arch.lock` and `arch/arch.accepted`, those that are
  there; who asks is told whether anything moved. A spec at `<root>/arch/arch.spec` is where it belongs, and is never
  moved, wherever who asks is: in `arch/` too.
- Writing one of its files makes `arch/` when it is not there. A file that is not there is none; one that cannot be
  read is an error that names it.

## Beginning

- Where there is no spec, here or above as far as a repository is looked for (else: `there is an arch/arch.spec
  already`, or of one above, `there is an arch/arch.spec above, in <root>`), a beginning names each language of the
  catalog whose endings a file here has (`main.js` gives JavaScript), then the rules `cycles` and `versions` and
  their checks (`cycles "files"`, `versions`), then comments saying that layers come next, after `linter add uses`,
  and that what is wrong today may be accepted with `linter accept`, as a person decides. No file in a language of
  the catalog is an error: `no file here is in a language of v0.1.4`; a rule not in the catalog too.
- The beginning is written only when asked: when what it names cannot be fetched, nothing is left behind, not even
  `arch/`, and beginning again is possible.

## The lock

- To lock is to take the SHA-256 of the spec's text, and of each module the spec names by an `https://` address: as
  known already (from the last lock, or the catalog), else fetched now. A module named by a path in the repository
  is read from there, and not locked.
- Checking and showing the project need the lock to be there and of this very text: else `there is no arch.lock:
  run \`linter lock\``, or `arch.spec changed since it was locked: run \`linter lock\` if it is meant`.
- Writing the spec, describing and placing a file use the last lock as it is, or none.
- A module by address is used only as locked: one that is not is an error that names it.

## Reading the project

The project is its root, its spec, its code read and its untracked files. Before code is read:

- A repository inside, that the spec does not ignore, stops it: `inner/ is a Git repository of its own, so nothing
  was checked: have .gitignore leave it out, make it a submodule, or ignore it in arch.spec with a reason`.
- Code installed or built, not written here, stops it, unless the spec ignores it: a directory marked so by a
  language of the spec (`node_modules` for JavaScript, a directory with `pyvenv.cfg` for Python). The mark counts
  also where Git ignores it. Only the outermost of such directories is told, with how many files it has
  (`node_modules: 2 files`, `env: 1 file`), at most ten and then `and 3 more`, and how to mend it: have
  `.gitignore` leave it out, or `ignore "<directory>/**" reason="<why>"`.
- What the spec ignores is not read, and what it calls tests is read as tests.

## Checking

- A check reads the project, loads every rule the spec names from its module, and runs them; who asks gets what was
  found. With programs left out, the rules that run them are not asked and are listed as
  such: nothing they would find, nor any finding about them, is there.
- A judgment is a check against the lock, then: what was accepted is told apart from what is new (below), and a
  spec not written as `linter fmt` writes it is one more problem, of the spec, with that hint.
- The spec is read strictly for both: a check that names a rule the spec does not name is an error, `arch.spec:7: no
  \`rule "uses" "<url>"\` is declared: linter add uses`.

## What was accepted

- To accept is to keep every problem a check finds, but those of the spec itself, of code that does not parse, and of
  a comment in the code that lets a rule off (`linter:allow each` that does not say why): each by its rule, its file
  and its message, as often as it was found. Not its line: a problem that moved is the same problem.
- Judging, each problem found takes one that was accepted, if one is left: it is known, not new. Accepted twice and
  found three times is two known and one new.
- What was accepted and is found no more is a problem of `arch/arch.accepted`: `knows a problem that is gone:
  a.rs: twice`, hint `` `linter forget` drops it ``; unless its rule was not asked, as nobody knows then.
- A firm finding, which its rule says nothing lets off, is never accepted: `accept` leaves it out and says how many
  it left (`2 problems are accepted, and 1 are not: nothing lets them off, so fix them`), and a problem accepted
  before, or written by hand, that a firm finding takes does not cover it: both are findings, the one of
  `arch/arch.accepted` `accepts a problem nothing lets off: a.rs: below`, hint `` `linter forget` drops it ``.
- To forget is to keep only what was accepted and is still found.
- The file begins with a comment, and has one line for each problem in a `problems` block. Any text reads back as it
  was: quotes, backslashes, line breaks, tabs, other control characters. A `layers` block, kept up to 0.1.3, is
  passed over; any other block, a line that names nothing, a problem that says nothing, or one that says more than
  its rule, its path and its message, is an error.

## Writing the spec

- To add rules or languages of the catalog is to write the line of each (`rule "uses" "<address>"`, `language
  "<address>"`) that the spec does not have yet, and to say of each whether it was added. A language whose name the
  spec has from elsewhere is refused, and nothing is written: `arch.spec has \`javascript\` already:
  languages/javascript.toml`.
- After adding, who asks is told the checks that name a rule the spec does not, and the rules no check uses.
- To move to other addresses is to have each quoted address in the spec become the other, everywhere; the spec must
  still read.
- To format is to write the spec in its one form, and to say whether that changed it.
- While it is written, the spec is read leniently: a check may name a rule not named yet.

## Asked of the spec and the catalog

- Of a name: a rule the spec names says what its module says of itself; else a language the spec names, what its
  definition says. Neither is nothing.
- Of a file: whether the first language of the spec that reads it has it be one with the directory of its name.
- Of the catalog: an entry by its exact name; the line that names it in a spec; and what it is in one line: the
  first sentence of what it says, after its name, line breaks as spaces. Of "`uses`: the layers this one may
  depend on. And more.", that is `the layers this one may depend on`. A catalog that does not read is `is no
  catalog`; a language's definition that does not, an error naming it. Asked for the release with none built in:
  `this program was built by hand, and knows no release: https://github.com/opentyped/linter/releases has those
  that do`.

## What is not required

How code and manifests are read, and what each rule finds, are the packages' below: this one runs them whole, and
its tests use that, but keeps no rule of them. Nobody asks it which files there are, or what is accepted, apart from
the above.
