# Requirements: what a rule stands on

A rule is a small program the linter runs apart, once for each line of the spec that names it, on the area of the
spec where that line is. This is what every rule is built on: it is handed the line and the area, asks about files
there and anywhere else in the repository, may run a program the spec lets it run, and answers with findings, or
with why the line cannot be checked. It also says what the rule is, in the rule's own words.

## What it is given

- **The rule's source**, for the comment it begins with: `//! Says which layers a layer may use.`
- **The line of the spec**, as text: its name, arguments, properties and lines inside. How a line is read, and how
  what was left unread is refused, is the line's own to say.
- **The area**: the layers it is in, the outermost first (`domain`, `linting`; none at the top of the spec); the
  layers beside it, itself among them, each followed by those inside it written as a path (`runtime`,
  `runtime/host`), in the order the spec writes them; the layers inside it, the same way, or all at the top; and
  each instance of it, a directory or a file (`domain/linting`), the root being the empty path.
- **The files of the area**, by path from the root: all in its instances, Git ignoring none of them; those of them
  in a language the linter reads, tests aside; and those Git does not track yet.
- **Of any path of the repository**: whether it is there (one Git ignores is); whether it is in a language the
  linter reads; whether its language takes the files of a directory as one namespace; the directory its language has it be one
  with, `src/a/` of `src/a.rs`, when it has; its places in the spec, each
  a layer, the instance, and how general it is when the spec or a layer around says (std, external, domain,
  entrypoint, the most general first); its package: the path of the manifest that holds it, and whether that
  manifest says, of every dependency, the name code uses for it. Its text, read only.
- **Of a file in a language**, test code left out: its declarations, its pieces of code and the names written in it;
  whether its language says every declaration of a kind there is. And whether any language of the project has a
  kind at all.
- **A declaration**: its kind (file, module, class, struct, union, interface, trait, impl, enum, enum-member,
  type-alias, function, method, field, constant, variable, macro, as a spec writes them); its name; its file; its
  first line and how many lines; whether public; its parameters, the receiver aside, each with a name, a type as
  written, the project's declaration that type is (kind, name, file), and whether the type is from outside; what it
  returns, or a field's type, as written; the project's type it returns, alone, optional or with an error; the
  project's type it is a member of; what it implements or extends, as written; where the type it is written for
  leads (of an `impl`, its name; of a method written outside its type, its receiver), and of an `impl` where each
  it implements leads, as a name written does; its attributes as written
  (`deprecated(since = "1")`); a number for it and for the one around it; and what is directly inside it. The first
  declaration of a file is the file.
- **A piece of code**: its shape (branch, arm, match, loop, closure, call, return, literal, comment); its text; its
  first and last line; the piece around it, by its place in the same list; the declaration it is in; whether it is
  inside an attribute (`#[doc = "…"]`).
- **A name written**: its line; its text and where each part ends (`std::process::Command` at `std`,
  `std::process`, and whole); whether it is an import; the file that declares what it means, when known; where it
  leads; and what it stands for, each with its own text and where it leads (`run`, imported as `exec as run` from
  `child_process`, stands for `child_process.exec`). It leads to a file of the project; to several, all of one
  namespace, one for each innermost instance; to a package from outside, by name; to the language's own library;
  or nowhere known.
- **Of a manifest**: the dependencies it states, those it has only through others left out; what it, or a
  workspace written there, puts in place of one; what the workspaces around it offer to inherit, each with the
  workspace's path. A dependency: its package; its version as written (`^1.2`), or none; why it is needed (use, peer, or
  another) or unsaid; whether optional; where from (the registry, a directory, an address, a workspace above that
  does not say, or elsewhere); the name it inherits; its line.
- **A program run**, in a directory, with arguments: its status, none when a signal ended it; what it printed;
  what it complained of. Or why it did not run: which runs the spec allows is the linter's to judge. And the
  repository's own path, to read what a program prints.

Nothing else: no clock, no network, nothing written.

## What it gives back

- To the linter: what the rule is; and for one line on one area, its findings, or a refusal: a sentence for who
  wrote the spec, which the linter puts after the line's number.
- A finding: a path from the root, the root being the empty path; a line or none; a message; what to do, or nothing;
  whether it is firm, which nothing lets off.
  One about the spec is of the spec itself, and the linter gives it the line that asked.
- To a rule: all it is given, above, and what the rules below say.

## Rules

**One run.** A refusal of the rule is told as it is. Otherwise, whatever of the line the rule never read is refused
(`cycles "files" max=3`: `` `cycles` has no property `max` ``): no setting is ignored in silence.

**Anywhere.** A rule asks of files outside its area too: `uses` asks the places of whatever a name leads to. A
path's places and package are the same however often asked in one run, and asking again costs nothing.

**Text.** A file that is not text (an image) has none. One that cannot be read is a refusal naming its path: not
there and not readable are two things.

**Unit.** A file is one, except in a language whose files of a directory are one namespace (Go): there the
directory is, `.` at the root.

**Kinds.** Written as a spec writes them, several joined by `|` (`struct|enum`), and given back as written. A word
that is no kind is refused with all kinds listed. Where the area has code, a kind no language of the project has is
refused: ``no language here has a `union` ``. Where it has none, nothing is.

**Every one there is.** Before a rule counts declarations of a kind in a file, the file's language must say each
one there is; if not, refused: ``the language of a.py does not say each field there is: give a `path` ``. A file
in no language declares nothing, and so says each.

**Path filters.** Globs joined by `|`, each trimmed; `*` never crosses `/`, `**` does. The files given are those any
glob takes; no filter takes all. Each glob that is none is a finding of the spec (`` `[a` is no path: … ``); each
that takes no file given is one too, ``no code is in `lib.rs` ``, "fix the path, or remove it"; when it has no `/`
and `**/` before it would take some, the hint is `` `**/lib.rs` is in every directory ``.

**Together.** Two files are together when they are in the same innermost instance and held by the same manifest;
two in no instance and held by none are too.

**In a layer.** A layer is named as a path of names, the outermost first. Places are in it when they begin with
those names in order: `runtime`, `host`, `wasm` are in `runtime` and in `runtime/host`, not in `host`.

**Published.** A dependency is published when it comes from the registry and is no peer: what a peer may be is a
range, and nothing is taken.

**Names.** A glob is matched as words are: `*` any text, `|` either. A glob names a name when it names
- its whole text or a leading part: `std::process` names `std::process::Command::new`;
- for all of something (`std::process::*`) that does not lead into the project, anything in it:
  `std::process::Command`;
- the package from outside it leads to: `ureq` names `get` imported from it;
- what it stands for, by the same, taken as from outside.

A name is the project's own when it is one word and leads to a file of the project: an `exec` declared here is not
the `exec` a spec denies. Its packages are the outside ones it, or what it stands for, leads to. It is said as
written, with what it stands for: `` `run`, which is `child_process.exec` ``, several joined by "or". The files it
leads to are its one or its several; none for a package, the library, or nowhere known.

**Programs.** A path a program prints is given from the root: relative, from where it ran (`src/main.rs` printed in
`apps/linter` is `apps/linter/src/main.rs`); absolute and inside the repository, without the root; else as printed.
A program that failed is a finding at the directory it ran in: `` `cargo fmt --check` ended with status 1: `` and
the first 20 lines of what it complained of, or of what it printed when it complained of nothing.

**Said alike by every rule.** What is nowhere, as under path filters. What does not belong: at its path, "does not
belong here", "what may be here: " and what the spec allows. Not formatted: at its path, "is not formatted", the
command that formats it as what to do. What a spec allows is said back as written, joined by ", ".

## No requirements

No rule asks for, so the design leaves out: the modules around a declaration; the type a member is of as text; the
path a name is written in (the rule asked that file); the name of what a name means, beside its file; the name code
uses for a dependency, or whether it is renamed; which library a name leads into. Not here: findings sorted or told
once, exceptions, the line's number, which programs a rule may run and in which directories, and telling of an
allowed program never run: the linter does those.
