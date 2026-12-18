# Requirements: what arch.spec says, read

It reads `arch.spec`, the text in which a person says what a repository is held to, and gives it back as what each
line means: the modules it names, the layers and where they are, the checks and where they hold, what is left out.
It says which layers a file is in, writes a spec in its one form, adds a line that names a module, and keeps the lock
that pins what the spec names. Both are kept beside each other: `arch/arch.spec` and `arch/arch.lock`, from the root.

## What it is given

- **The text of a spec**, in [KDL](https://kdl.dev).
- **A file**: its path from the root, and whether its language has a file be one with the directory of its name
  (Rust: `api.rs` is what `api/` holds); or all the files there are, so.
- **A chain of layers**, by name from the top: `apps`, `api`.
- **A module to name**: a language by its URL, or a rule by its name and URL.
- **The text of a lock**, or what a lock holds, to be written.
- **A word** of the spec: `tests`.

Nothing else: it reads no disk and no network; the digests of what it pins are given to it.

## What it gives back

- **The spec**, each part with its line:
  - the languages and the architects, each where its file is: a URL, or a path from the root; in the order written;
  - the rules: the name checks call it by, where its module is, the commands it may run (a program, and what its
    arguments start with);
  - the layers, nested: name, what it is for, how general it says it is, its paths as written, those inside it;
  - the checks, in the order written: the rule's name; the line as the rule reads it (its arguments, properties and
    lines inside, at any depth, less its `except` lines); the layers around it, outermost first, none at the top;
    its text as written; and where it does not hold, each `except` with its paths and line;
  - what is not looked at (`ignore`), and what more is test code (`tests`), each line apart with its paths;
  - every module it names: the languages, then the rules.
- **The same, unfinished**: checks of rules it does not declare pass, and which checks those are is said.
- **The places of a file**, outermost first: each the layer's name, the instance it is in (the path from the root of
  the directory or file a path of the layer matched), and how general it is.
- **Of all the files**: each path of a layer where no file is, with its layer; and two layers beside each other that
  both claim one file.
- **The layers inside a chain**, at every depth, named from there: `models`, `api`, `api/routes`.
- **Of an `ignore`, `tests` or `except` line**: whether a path is among its paths; whether one of them is that file
  named as it is, not a pattern; of the paths given, those of its patterns that match none, as written.
- **The spec with a module named**, or that it is named already; the line that names one: `rule "uses" "<url>"`.
- **The spec in its one form.**
- **The lock**: the SHA-256 of the spec, and that of what each URL answered, by URL; and its text.
- **What the spec's own words mean**: all of it, as `linter describe arch.spec` shows it; or what of it speaks of one
  word.

## The rules it keeps

**Reading.** A text that is no KDL is refused at its first mistake. Every refusal names the line it is about,
counting from 1: `arch.spec:2: …`; one inside a layer, the line inside it.

- `language`, `architect`, `rule`, `ignore` and `tests` are said at the top; in a layer each is refused, as
  belonging outside every layer. `model` is refused: it is not said here since 0.1.4. `layer` is said at the top
  and in layers, `describe` in a layer. Any other word is a check.
- Whatever a word of the spec is given and does not read is refused: a property (`language "x" y=1`), an argument
  more, a line inside one that takes none (`tests "a" { except "b" reason="c" }`).
- `language "<where>"` and `architect "<where>"` take one text; the same one twice is refused.
- `rule "<name>" "<where>"` takes two texts. A name that is a word of the spec (`layer`, `describe`, `language`,
  `model`, `architect`, `rule`, `ignore`, `tests`) is refused, and so is one name twice. Inside, only `run`, each
  with one or more commands, none blank: `rule "answers" "rules/answers.wasm" { run "scripts/answers" }`.
- `ignore` and `except` take one or more paths and a `reason=` that is not blank. `tests` takes paths alone.
- `layer "<name>" "<path>"…` takes a name and one path or more. Two layers beside each other of one name are
  refused; in different layers, one name is two layers. Inside it, at most one `describe`; all else is read as at
  the top: layers and checks.
- `describe <level> "<what it is for>"`: what it is for comes last and is not blank, nor a level; the level may be
  left out. A level is `std`, `external`, `domain` or `entrypoint`, the most general first; another word is refused
  with these four. A layer that says no level is as general as the nearest layer around it that says one.
- A check is its rule's to judge: what it takes is not refused here. Its values are texts, whole numbers that fit in
  64 bits with a sign, fractions, `#true` and `#false`; `#null` is refused, as saying nothing, and so is one
  property given twice in one line.
- Each check names a rule the spec declares; the first that does not is refused:
  `` arch.spec:2: no `rule "names" "<url>"` is declared: linter add names ``. Unfinished, it is not.
- A path is a pattern: from the root at the top, from the instance around it in a layer. `*` is one name and never
  crosses `/`; `**` is any number of them. One that is no pattern is refused.

**Placing a file.** Layers beside each other are tried in the order written, and the first that claims the file
holds it. A layer claims a file when one of its paths matches a directory the file is in, the shortest first, or the
file itself; what matched is the instance. With `layer "apps" "apps/*" { layer "api" "src/api"; layer "main"
"src/*.rs" }`:

- `apps/server/Cargo.toml` is in `apps`, instance `apps/server`; `README.md` is in no layer, nor is an empty path;
- the layers inside are tried on the path below the instance: `apps/server/src/api/routes/users.rs` is in `apps`,
  then `api`, instance `apps/server/src/api`;
- a file one with the directory of its name is that directory too: Rust's `apps/server/src/api.rs` is in `api`,
  instance `apps/server/src/api`; where the language has no such thing, `src/api` does not claim `src/api.rs`;
- a file a path matches itself is its instance: in such a language without its ending (`src/main.rs` is in `main`,
  instance `apps/server/src/main`; `.gitignore` has no ending), else as it is (`apps/server/src/main.rs`).

Two layers that claim one file: going down the layers that hold it, the first two beside each other that do. A
path of a layer where no file is: one that would claim none, were it alone, so a file a layer before it holds
counts; inside a layer, only the files of its instances count, all of them together; the layers inside one where
no file is are not told of. Layers inside a chain: in the order written, each followed by those inside it; with no
chain, all; with a name that is not there, none.

**Naming a module.** A line that says it already, with the same word and texts in order, is left as it is. Else
the line goes after the last `language` line for a language; for a rule after the last `rule`, else the last
`language`; with neither, first. It goes after the whole of that line: what it holds inside, what it continues with
`\`, and a comment at its end (`language "a.toml" // why` keeps its comment); where more follows it on its line
(`rule "a" "a.wasm"; a`), the new line goes between. What is commented out (`// rule …`, `/- rule …`, `/* … */`)
is no line. All else stays as it was, to the byte. Where the line, once written, is not read as one, it is
refused at the line it is written on: `` arch.spec:3: no place for `…`: write it where modules are named ``.

**The one form.** It needs only KDL: an unfinished spec has one too. The lines at the top go by kind: languages,
rules and architects, `tests` and `ignore`, checks, layers; within a kind, as written; one blank line between kinds.
A comment above a line goes with it; one at the top, apart from the first line by a blank line, stays at the top;
one after the last line stays at the end; one at the end of a line stays there. Lines inside are four spaces
further in, a depth each. Of blank lines, at most one in a row, and none right after `{` or before `}`. Lines
inside stay on one line, `files { only "src" "tests" }`, apart by `; `, when they were written so, have no comment,
those inside them too, and it all fits in 120 columns; else each is on its own. A line goes on, after ` \`, four
spaces further in, before the first word that would not fit in 120 columns with ` \` after it. Values stay as
written; one space parts them. It ends in one line break. The form of a spec in its form is the same; it says what
the spec said: the same checks, the same layers.

**The lock.** TOML, under the line ``# Written by `linter lock`.``: `spec`, the spec's SHA-256, and `modules`, each
URL's, in the order of the URLs. One without modules has none. One that does not read is refused:
``arch.lock does not read: run `linter lock` ``.

**Its words.** For one word, the points of what the spec's words mean that write it in backticks, alone (`` `tests`
says what more is test code ``) or as it starts a line (`` `except "<path>"… reason="…"` ``), under a first line
saying it is a word of arch.spec; for a word no point speaks of, nothing.

## Not required

- Reading files, downloading modules, computing digests, and telling the person of a path that covers nothing, a
  rule no check uses, or two layers that overlap: who uses it does that, from what it gives.
- Adding an architect: only languages and rules are ever added.
- A place in the form for `model`: it is refused when read.
