# What the linter's commands must do

They are what can be done with a repository's spec, and what comes of each: one set of commands, given alike to a
person on the command line (`linter check`) and to an agent as tools (`check`, with its arguments as JSON). Who
asks: the command line, which prints the answer as text or, with `--json`, as JSON, and exits by it; and the agent's
server, which gives the agent the text. The repository itself, its lock, what was accepted, the catalog and checking
are the architecture's below: these commands only ask it, and say what came of it.

## What it is given

- A command, with its arguments; the directory where who asks is; the cache of what was fetched.
- From the architecture below: the repository found from that directory, or none; its spec, the lock as it was last
  written or as it must be for this very text; the project read (files, what each is in, what they use, what the spec
  ignores); checking, and what it found; the release's catalog, or none in a program built by hand.

## The commands, and what each gives back

Paths are as who asks writes them, from where they are: `../low/a.py` is fine, one outside the repository is an
error, and what is said of a file names it from the root.

- **init**: begins a spec where there is none, and locks it. What it names is locked first: one that cannot be had
  stops it before any spec is written. Gives back the text it wrote.
- **overview**: needs the lock. The layers, outermost first and as nested as the spec has them, one line each:
  `low [std]: what is general (1 files, 5 lines; uses high)`. That is its name; its paths, when they are not just
  its name; its level, when it has one; what it says it is; and, when a file is in it, how large it is. Lines are
  counted only of files a language reads, and are not said when none is. A layer with a path of `*` says how many
  there are: `api/*` with three directories is `3 of them, 12 files`. What it uses is told where two layers part:
  a file of `domain/linting` that uses one of `domain/indexing` gives `linting` a use of `domain/indexing`; a use
  from or to a file in no layer, or within one layer, is told nowhere, and a test's use is not counted. Then, `in no
  layer:`, the files no layer has, by their top directory (`arch (3 files)`), those at the top as `the root itself`;
  then, if any, `not looked at, as arch.spec says: 4 files`.
- **place** *path*: says where a file would be; it need not be there. A file is placed as the first language of the
  spec that reads its name has it (Rust's `api.rs` is with `api/`). Gives back the path; `no rule looks at it` if the
  spec ignores it, else `it is test code, which most rules leave out` if it is a test; each layer it is in, outermost
  first, as `in low [std], as low:` and below it each check of exactly that layer, as the spec writes it; `no layer
  has it` when none is; and `everywhere:` with the checks of no layer. JSON: `path`, `layers` (each `layer`, `within`,
  `to`), `everywhere`, and `note` when there is one. Uses the last lock as it is.
- **check** [*paths*] [`--no-run`]: needs the lock. Judges the repository, then keeps only what is about the paths
  asked: a finding in one of them, or about a directory one of them is in, and always those about `arch/arch.spec`.
  A path that is not there is an error, `there is no low/x.py`; `.` is all of it. Rules that run programs are asked
  unless it is told not to: a person tells it with `--no-run`; an agent's check leaves them out unless it says
  `no_run: false`. Gives back each new finding, `low/a.py:1: \`low\` uses \`high\` [uses,
  arch.spec:6]`, with no line when it is about no line, and its hint below it, indented; then `1 findings, 0 known,
  0 excepted`; then, if any, `not asked, as they run programs: clippy, tsc`. Known and excepted ones are counted,
  not told. JSON: `findings`, `known`, `excepted` (each `path`, `line`, `rule`, `message`, `hint`, `spec`) and
  `unasked`.
- **gaps** [`--max` *n*, 100]: needs the lock. What is left to describe, in sections, each a title and at most *n*
  lines, then `and 12 more`; a section with nothing is left out, and when all are, `nothing: arch.spec has a place for
  all`. The spec's own three files are nothing to describe. In order:
  - Files in no layer (`in no layer`), and files in a layer with layers inside it but in none of those (``in
    `sdk`, and in no layer inside it``), one section each. A directory stands for its files where every file below
    it, placed or not, is said the same: `new/: 2 .ts, 1 .sql`, else the file itself, `a.sh`. A file's ending is from
    its last dot, or its whole name: `Makefile`.
  - Layers that do not `describe` what they are, or whose level neither they nor a layer around them says:
    `low/inner (arch.spec:12)`.
  - Layers with no check of their own, nor in a layer inside them.
  - Paths of layers that no file is in: `api api/* (arch.spec:9)`.
  - Files no language of the spec reads, as one line of endings: `3 .md, 1 Makefile`.
  - Names imported and found neither here nor in a manifest, by their first part (`serde::de::Error` is `serde`,
    `lodash/fp` is `lodash`) unless that is where the language begins from the package or the file itself
    (`crate::x`, `./wallet`, `.models`), which are said whole: `serde (4)`.
  - Names imported of a package here, known only to be of that package and not of which of its files: `ui (2)`.

  Counted lines are most first; as many, by name.
- **catalog**: the release's rules and languages, one line each: its subject (`architecture`, `code`, `files`,
  `tool`, `language`), its name and what it is in one line. JSON: each `name`, `subject`, `is`. A program built by
  hand has no release, and says so.
- **describe** *names*: one or more; works where there is no spec. `arch.spec` says how a spec is written. For a
  name the spec has, what its rule or language says of itself; else the release's words, with `to have it: linter
  add uses`. Where what the spec names cannot be read, the release's words, with `this is the release's: what the
  spec names could not be read: …`, or the error if the release has none. With the release's example, `Held against
  its example:`, its spec, `it finds:` and what it finds. A name that is neither is a word of a spec (`tests`): ``
  `tests` is a word of arch.spec itself; `linter describe arch.spec` has all of them.``, then each point of that
  saying that names it; else ``no rule or language, and no word of arch.spec, is called `x` ``. JSON: each `name`,
  `about`, `example` (`spec`, `findings`), `note`.
- **add** *names*: of the release's catalog only; one that is not is ``no rule or language is called `x` ``, and
  nothing is written. Names each in the spec, and locks it again only if it was locked: a spec changed before is
  for who changed it. Says ``arch.spec names `uses` now`` for each added, or `arch.spec names that already`; of
  those added that no check uses, `no line uses it yet, and how one does: linter describe uses`; then `it uses others
  it does not name: linter add once`, or, if there are none and it was not locked, `it is not locked, as it was
  changed before: linter lock`. JSON: `added`, `locked`, `lacking`, `idle`.
- **lock** [`--update`]: says `locked`. A module's SHA-256 is taken as the last lock or the release's catalog knows
  it, else fetched; with `--update`, every address is fetched again and nothing known is trusted.
- **fmt**: writes the spec in its one form and locks it, `written in its form, and locked`; or `it is written so
  already`, and changes nothing.
- **accept**: needs the lock. Runs every rule, programs too, and accepts all it finds now, in place of what was
  accepted before: `3 problems are accepted`; but what is firm, which nothing lets off: `3 problems are accepted,
  and 1 are not: nothing lets them off, so fix them`.
- **forget**: needs the lock. Runs every rule, programs too, and keeps of what was accepted only what is still
  found: `1 problems are still accepted`.
- **upgrade**: moves a spec from where it was before 0.1.4 into `arch/`, then needs the lock. Each module the spec
  names where this release keeps its own, under another version (`…/download/v0.1.3/uses.wasm`), becomes the same
  file of this release's version; one this release has no more stays, `v0.1.4 has no once.wasm: <address> stays`.
  Others are left as they are. Locks, and says `2 of v0.1.4 now, and locked`, and `it is in arch/ now, with what is
  beside it` if it moved.

## The rules it keeps

- What changes what the spec names, or what is accepted, is for the person: `accept`, `forget`, `upgrade` and `lock
  --update` are not offered to an agent, and are refused if it asks: ``\`accept\` is for the person to decide: ask
  them``. All else is the same for both.
- An answer is well unless it is a check with a new finding: the command line exits 0 when well, 1 when not, 2 on an
  error, which it prints.
- The JSON of an answer is what it gives back, not wrapped: of a check, `findings[0].rule`; of a text, the text.

## What is not required

Nothing asks it for the page, which reads the repository itself, nor for the architects. How placing, checking,
locking and accepting are done is the architecture's below; these commands neither change nor repeat its rules.
How long an agent's answer may be is its server's.
