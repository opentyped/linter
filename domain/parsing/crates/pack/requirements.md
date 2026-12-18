# What every pack shares

A pack teaches the linter one package manager: npm, Cargo, Go modules, Maven, Composer, pub, pyproject, .NET,
Foundry. It is a sandboxed module the linter runs, given texts and never the disk or the network. What is here is
what all of them share, so that each says only what is its manager's own.

## Who asks

- Each pack, when it is built: it names the answers it has, and has the others given for it. It reads the formats
  its manager writes, and says what it found starting from the defaults below.
- The linter, which runs the module: it asks the four questions below and nothing else.

## The four questions

1. **What does this manifest say?** Given the text of a manifest (`package.json`, `Cargo.toml`, `go.mod`,
   `pom.xml`) and the texts of the manifests it is under, as the linter found them. The answer is the package: its
   name and the name code calls it by, its version, where its code is, what it needs, what it replaces, which
   workspace it inherits from, and what it says as a workspace; or why it cannot be read.
2. **What does this workspace file say?** Given its text (`pnpm-workspace.yaml`, `go.work`): its members, what it
   offers them, what it replaces; or why it cannot be read.
3. **Which names does this file give to paths?** Given the file's name and text (`tsconfig.json`, the `imports`
   of `package.json`, `foundry.toml`, `remappings.txt`): the names, the files it extends, what it covers; or why
   it cannot be read.
4. **Does this version fit what is needed?** Given a version, or none, and what is needed (`1.4.0` and `^1.2`):
   yes, no, or not known.

The rules of every answer:

- The text of a file is read without a byte order mark at its start: a `package.json` saved with one is read as
  if it had none.
- An error says every cause, the outermost first, so that a person sees why: "invalid table header: expected `]`
  at line 3". The linter puts the file's path before it.
- What a pack does not answer is answered for it:
  - whether a version fits is not known;
  - a workspace file is an error, "this manager has no such file": the linter asks only of a file the language
    names, so the question is a mistake;
  - names are an error, "nothing here has such names", for the same reason;
  - a pack that knows names and no manifest, as Foundry's remappings, answers a manifest with the error "there
    is no manifest to read".

## What is assumed where a pack says nothing

**A dependency**, named by a manifest at a line: code calls it by its package's name, and it is not renamed (Cargo's
`foo = { package = "bar" }` is a rename); its version is not said; what it is for is not said, until the pack says
use, build, development, peer or indirect; it is not optional; it comes from the registry; it is inherited from no
workspace.

**A version** as written: blanks around it are not part of it, and one that is empty or missing is not said.
`" 1.2.0 "` is `1.2.0`; `""` is no version. A version read here is never "unknown": only a pack says that, as
Cargo does of a version that is not text.

**A manifest**, given its package's name or none: code calls the package by that name (Cargo's `[lib] name` says
another); it inherits from no workspace above it and is none itself; it has no source roots, programs, entry
points, dependencies or version, and replaces nothing; and code reaches only what it needs, not what is installed
in directories above, as Node's `node_modules` are.

**A workspace**, given the patterns of its members (`packages/*`, and `!packages/old` to leave one out):

- its own directory is a member, before the patterns given: a Cargo root that is also a package is in its own
  workspace. A pack whose manager says otherwise says so: `go.work` has only what `use` names.
- a member is used where its version fits what another needs, unless the pack says otherwise or that it is not
  known, as pnpm's `linkWorkspacePackages` does;
- all it offers is known; it offers nothing and replaces nothing;
- what its members replace is each member's own: only a pack says that those of one are for all, as Go's
  workspace does.

**A replacement** made of a dependency replaces every version of that package, whether or not its own version fits
what is needed: npm's `"overrides": { "foo": "1.0.0" }`.

**What a manifest replaces** goes with the workspace it says, if it says one, and else with itself: Cargo's
`[patch]` in a workspace root is for every member; `overrides` in a root `package.json` are for the whole tree.

## Reading what managers write

**JSON**, as npm and Composer take it:

- Strict: no comments, trailing commas, unquoted keys, single quotes, hexadecimal, leading `+`, bare `.5`, `NaN`
  or `Infinity`. `{ "a": 1, }`, `{ a: 1 }` and `{} // no` are errors, and so is an empty file.
- Escapes are decoded, a surrogate pair as one character: `"\ud83d\ude80"` is 🚀.
- A key said twice counts by its last: in `{ "c": "1", "d": "2", "c": "3" }`, `c` is `3`. Its keys listed are `d`
  then `c`, each once, where its last stands, and each with the line of that key.
- A value is text only when it is a string: `"version": 1` gives no text. What is not an object has no keys, and
  what is not a list has no items; a list's items are in order.
- **Settings JSON**, as TypeScript takes `tsconfig.json`: comments and trailing commas are allowed, and nothing
  else looser.

**TOML**, as in `Cargo.toml` and `pyproject.toml`:

- A value is found by a path of keys: `package.version`, `tool.poetry.dependencies`. A step that is not a table
  finds nothing.
- A value is text only when it is a string; a list's texts are its strings, in order: `members = ["a", 1]` is
  `a`.
- The keys of a table are listed, each with the line of its key.

**Lines** are counted from 1, by line feeds: a place in a text, counted in bytes, is on the line it is in, and a
place past the end is on the last line.

## Not required

Nobody asks for these, so the design leaves them out:

- Reading YAML or XML: pnpm, pub, Maven and .NET read those as their own.
- A TOML key that has a dot in it, found by a path; the line of a value, rather than of its key.
- JSON looser than settings JSON, as JSON5's single quotes.
- Comparing versions: each pack knows its manager's rules, or answers that it does not.
- Writing a manifest, or reading anything but the texts given.
