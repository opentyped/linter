# Pack: concepts

A pack is one package manager taught to the linter. This crate holds what every pack shares: the texts it is given,
the readers of JSON and TOML, the answers it gives and how they are made where it says nothing, and the guest the
linter runs. Each pack is a kind of `Pack`, and says only what is its own manager's.

The answers are the records of `domain/parsing/package.wit`, the contract between a pack and the linter, in the
words of this crate: the bindings made from it (`guest/bindings.rs`) declare them, and this crate gives each the
makers and defaults a pack builds it with, in a file named for it, which re-exports it: `Source` is found in
`dependency.rs`, `Reach` in `workspace.rs`, and `lib.rs` re-exports them from there. There is no second set of
types to translate into: what a pack builds is what is sent, and what the linter reads.

## 1. The concepts

### Primitive values

- **`Line`** (`text/line.rs`): a line number in a text, counted from 1.
- **`Text`** (`text.rs`): the content of a file, without a byte order mark at its start. It alone strips the mark,
  once, when it is made, and it alone knows where its lines start. Asked: `content`; and, by the readers of this
  crate alone, `line_of(byte place) -> Line` (by line feeds; a place past the end is on the last line). Byte
  places count in the content without the mark, which is the content every reader parses.
- **`Key`** (`key.rs`): a key of a JSON object or TOML table as written, escapes read. Holds its name and the
  `Line` it is on.
- A path is text, `/`-separated, from the directory of the file that writes it; a pack turns one written from
  anywhere else (tsconfig's `baseUrl`, Cargo's `workspace = "../.."`) into that, or says where it is from (an
  alias file's `Location`). A glob is text too, `*` any name and `**` any number of them.
- What cannot be read is an `anyhow` error whose causes are said outermost first, joined by `: ` ("invalid table
  header: expected `]` at line 3"); the linter puts the file's path before it. A question a pack has no answer to
  is refused in `Pack`'s default for it, with its sentence. The linter is sent text, so it tells neither apart,
  and nothing here gives them types.

### Versions

- **`Version`** (`version.rs`): a version a manifest says, the one its package is or the one a replacement
  replaces: `Unsaid` (the default: what the package inherits from may say it; a replacement replaces every one),
  `Unknown` (it depends on what is not in the texts given), or `Said(text)`. Made by `written(text?) ->
  Version?`: `" 1.2.0 "` is `Said("1.2.0")`; `""` or nothing is none, which the pack makes the default, or
  `Unknown` where its manager says that nothing written is not known (Maven, .NET). A reader never says
  `Unknown`: only a pack does, as Cargo does of a version that is not text. `version.rs` re-exports
  `Requirement` and `Fit` from the files below it.
- **`Requirement`** (`version/requirement.rs`): the versions a dependency takes, as written (`^1.2`, `>=1, <2`):
  `Unsaid` (the default: what the dependency inherits from may say them), `Unknown`, or `Said(text)`. Made as a
  `Version` is, by the same rule written again: `written(text?) -> Requirement?`. Each trims its own text, so
  that `version.rs`, which re-exports it, and `requirement.rs` do not need each other. This crate never compares a version with a requirement: that is
  each pack's, by its manager's rules.
- **`Fit`** (`version/fit.rs`): whether a version is one a requirement takes: `Yes`, `No` or `Unknown`, and from
  a `bool`.

### Dependencies

- **`Purpose`** (re-exported by `dependency.rs`): what a dependency is for: `Use`, `Build`, `Peer`, `Development` or `Indirect`.
- **`Source`** (`dependency.rs`): where a dependency's package is taken from: `Registry` (the default); `Member`, the package of the
  project that has its name, one of its workspace first, whatever its version; `Linked`, the one of its
  workspace that has its name where its version fits and the workspace links it, else the registry; `Local(path)`;
  `Address(text)`, a repository or a file elsewhere; `Inherited(name)`, where the workspace its package inherits
  from says, which calls it `name`; `Unknown`, which the linter says where it cannot tell.
- **`Name`** (`dependency.rs`): the name code calls a dependency by: `Own(text)`, its package's own name as code writes it (Cargo's
  `-` as `_`, pub's `package:`); `Given(text)`, a name its manifest gives it whatever its package's is (Cargo's
  `foo = { package = "bar" }`); or `Namespaced`, none, where code names what is in packages and not packages.
- **`Dependency`** (`dependency.rs`): a package a manifest names as needed, at a line. Holds `package` (what
  manifests call it), `called` (a `Name`), `line`, `requirement`, `purpose?` (none until the pack says),
  `optional`, `source`, and `inherited?`, what the workspace it was inherited from calls it, which only the
  linter says. Made by `on(package, line)` with every default: called by its own name, `Unsaid`, no purpose, not
  optional, `Registry`, inherited from nothing.
- **`Replacement`** (`replacement.rs`): a package taken in place of another wherever that one is needed. Holds
  `version` (which version of the package it replaces), `when_fits` (whether it is taken only where its own
  version fits what is needed) and `by` (the `Dependency` taken in its place: the replaced package, from elsewhere
  or of another version; npm's `"foo": "1.0.0"` is `foo` at `1.0.0`; Go's `replace a => b v1.2.0` is `a` from
  `b` at `v1.2.0`). Made by `of(by)`: every version, whether or not its own fits. Whether it replaces what a
  package needs is the linter's to say, since it alone knows the others.

### Workspaces

- **`Pattern`** (`workspace/pattern.rs`): a glob that takes directories in, `Include(glob)`, or leaves them out,
  `Exclude(glob)`. Made by `written(text)`, where a leading `!` leaves out.
- **`Members`** (`workspace/members.rs`): which directories a workspace has as packages. Holds `root` (whether its
  own directory is one) and the `Pattern`s in order, a later one overruling an earlier. Made by `of(patterns)`:
  its own directory is one, before the patterns. A pack whose manager says otherwise asks `without_root()`
  (`go.work` has only what `use` names). Matching patterns to directories is the linter's: a pack never sees the
  disk.
- **`Linking`** (re-exported by `workspace.rs`, as `Offer`, `Offers` and `Reach` are): when a workspace uses its own member for what another member needs: `WhenFits` (the default),
  `Never`, or `Unknown` (pnpm's `linkWorkspacePackages`, where what it does depends on which pnpm it is).
- **`Offer`**: what a workspace has for its members to inherit, by the `name` they ask for it with, and the
  `dependency` they then need. **`Offers`**: `Known(Offer*)`, all of them, or `Partial(Offer*)`, these and maybe
  more that are said elsewhere (Bun's catalogs in a `package.json`). A workspace offers none, known, until its
  pack says.
- **`Reach`**: whom what a member of a workspace replaces is for: `Member` (that member alone, the default) or
  `Workspace` (every member, as in Go's workspace).
- **`Workspace`** (`workspace.rs`): packages worked on together. Holds `members`, `linking`, `offers`,
  `replacements` (its own, in order, each for every member) and the `reach` of what its members replace. Made by
  `of(members)` with every default. One concept for both places it is said: a workspace file (`go.work`,
  `pnpm-workspace.yaml`) and a manifest that is a workspace's root.

### Packages

- **`Entry`** (`manifest/layout.rs`): a file code gets by a name in the package: the `name` after the package's (empty for the package
  itself, `*` any text once) and the `path`, empty where nothing is offered by that name.
- **`Layout`** (`manifest/layout.rs`): where a package's code is: `roots` (the directories its modules start in),
  `programs` (the directories where each file or directory is a program) and `entries`; all empty by default.
- **`Visibility`** (`manifest.rs`, as `Parent` and `Place` are): what packages code of a package can name besides its own: `Declared` (those its manifest
  needs, the default), `Transitive` (and what they need: .NET), `Workspace` (and those of its workspace: Go) or
  `Installed` (and those installed in directories above, as Node's `node_modules`).
- **`Parent`**: what a package inherits from: `Nearest` (the nearest workspace around it), `At(Place)` (the
  package of another manifest, its workspace and what that inherits: Maven's `<parent>`, Cargo's `workspace =
  "../.."`) or `Elsewhere` (not in the project, so not known). A **`Place`** holds the manifest's `path`, or its
  directory's, and the `name` and `version?` the package there must have.
- **`Manifest`** (`manifest.rs`): what a manifest says. Holds `name?`, `called?` (the name code of others calls it
  by, when that is known: Cargo's `[lib] name`), `version`, `inherits?`, `workspace?` (the one it is the root
  of), `layout`, `dependencies` (in the order written), `visibility` and `replacements` (its own, in order). Made
  by `named(name?)`: called by its name, `Unsaid`, inheriting from nothing, the root of nothing, with an empty
  layout, no dependency or replacement, and `Declared`. What it replaces is its own, root or not: the linter gives
  what a workspace's root replaces to every member, as it does what the workspace replaces.

### Alias files

An alias file is a file that gives names to paths: `tsconfig.json`, the `imports` of `package.json`,
`foundry.toml`, `remappings.txt`. Its records are under `pack::alias`, so that a `Location` or a `File` is read as
one of an alias file; `alias.rs` re-exports them, and `alias/coverage.rs` its own.

- **`Location`**: a path an alias file writes, with the directory it is from: `Writer(path)`, the file that writes
  it, or `Asker(path)`, the file that extends that one and asks (tsconfig's `${configDir}`).
- **`File`**: another alias file, by the names it may have, the first that is there being the one:
  `Beside(paths)`, from the directory of the file that names it, or `Package(names)`, in a package, by its name
  and the path in it.
- **`Alias`**: a name a file gives to paths (`@app/*`, `@oz/`, `#util`), and its `targets`, `Location`s of which
  the first that is there counts; none where it is nothing of the project.
- **`Coverage`** (`alias/coverage.rs`): which files an alias file is for: `files?`, `include?` and `exclude?`,
  each `Location`s. The default says none of them: all that is below the file.
- **`Settings`** (`alias.rs`): what an alias file says of names for paths: the `File`s it `extends` (the last
  before the others), the `references` that speak for parts of what is below it, a `base?` `Location` that
  targets are from and where a name no alias is for is looked for, its `aliases?` in the order written, and its
  `coverage`. The default extends nothing, has no aliases and covers everything.

### Readers

- **`json::Document`**: a JSON text, read. Made by `strict(Text)` (as npm and Composer read: no comments, trailing
  commas, unquoted keys, single quotes, hexadecimal, leading `+`, bare `.5`, `NaN`, `Infinity`) or `jsonc(Text)`
  (as TypeScript reads `tsconfig.json`: the same, with comments and trailing commas), each failing as an error.
  Two makers, not one with a mode: each is a grammar. In both an empty text is an error. Escapes are decoded, a
  surrogate pair as one character. Asked: `root -> json::Value`.
- **`json::Value`**: a value in a JSON document. Asked: `text?` (only of a string: `"version": 1` gives none),
  `at(name) -> Value?` (the last of a key said twice), `entries` (of an object, each `Key` once, where its last
  stands, with the line of that last, and what is under it; none of anything else), `items` (of a list, in order;
  none of anything else), `line`.
- **`toml::Root`**: a TOML text, read: the table at its top, which TOML calls its root. Made by `read(Text)`.
  Asked: `item -> toml::Item`.
- **`toml::Item`**: a value in a TOML document. Asked: `at(steps) -> Item?` (a path of keys, as `["package",
  "version"]`; a step on what is not a table finds nothing), `text?` (only of a string), `boolean?`, `items`,
  `texts` (the strings of a list, in order: `["a", 1]` is `a`), `entries` (of a table, each `Key` with its line,
  and what is under it), `line`.

Both readers stand on a parser library that gives the byte place of each key and of each fault (`jsonc-parser`,
`toml`); the reader turns a place into a `Line` through the `Text`, and a fault into an error whose causes are the
library's.

### The pack and its guest

- **`Pack`** (`pack.rs`): one package manager as the linter knows it. It alone answers the four questions. A pack
  answers those its manager has; each other one is answered for it, once, here:

  | Question                       | Answer                   | Given for a pack that does not answer              |
  |--------------------------------|--------------------------|----------------------------------------------------|
  | `manifest(text, above)`        | `Manifest`, or an error  | "there is no manifest to read"                     |
  | `workspace(text)`              | `Workspace`, or an error | "this manager has no such file"                    |
  | `alias_file(name, text)`       | `Settings`, or an error  | "nothing here has such names"                      |
  | `fits(version?, requirement)`  | `Fit`                    | `Unknown`                                          |

  `text` is a `Text`; `above` are the `Text`s of the manifests it is under, nearest first, as the linter found
  them; `name` is the file's name, which is how a pack tells `tsconfig.json` from `remappings.txt`. `fits` takes
  the texts of a `Version` and a `Requirement` that the pack said.
- **The guest** (`guest.rs`): what the linter runs in its sandbox, made of one `Pack` by `pack::guest!(Pack)`.
  It is given texts, never the disk or the network. It has the four entry points of `package.wit`, one per
  question and named as it is (`alias-file` there): each makes the `Text`s, asks its pack, and sends the answer, an error as its text
  with every cause. It is the only part that knows the sandbox's boundary.

## 2. From the smaller to the larger

```
guest ── Pack ──answers──▶ Manifest │ Workspace │ Settings │ Fit │ error
Manifest
├── name?, called?, Version, inherits: Parent? ── Place, Visibility
├── Layout ── roots, programs, Entry*
├── Dependency* ── Name, line, Requirement, Purpose?, Source, inherited?
├── Replacement* ── Version, when_fits, by: Dependency
└── Workspace?
    ├── Members ── Pattern*
    ├── Linking
    ├── Offers ── Offer* ── Dependency
    ├── Replacement*
    └── Reach
Settings ── File*, Location?, Alias* ── Location*;  Coverage ── Location*
Text ── Line
json::Document, toml::Root ── Value, Item ── Key ── Line;  from Text;  fail as an error
```

## 3. The order

What each concept needs:

| Concept                                        | Needs                                                  |
|------------------------------------------------|--------------------------------------------------------|
| Line                                           | nothing                                                |
| Text, Key                                      | Line                                                   |
| the records of `package.wit`                   | nothing of this crate                                  |
| Version, Requirement, Fit                      | their records                                          |
| Dependency                                     | Line, Name, Requirement, Source                        |
| Replacement                                    | Dependency, Version                                    |
| Pattern, Members                               | their records                                          |
| Workspace                                      | Members, Linking, Offers, Reach                        |
| Layout, Manifest                               | Layout, Version, Visibility                            |
| Coverage, Settings                             | their records                                          |
| json/toml readers                              | Text, Key, Line                                        |
| Pack                                           | Text, Manifest, Workspace, Settings, Fit               |
| guest                                          | Pack, Text, the records                                |

The modules, each using only those in rows above it:

| Layer | Module                        | Concepts                                         | Uses                    |
|-------|-------------------------------|--------------------------------------------------|-------------------------|
| 0     | `text`                        | Text, Line                                       | nothing                 |
| 0     | `guest::bindings`             | the records, made from `package.wit`             | nothing                 |
| 1     | `key`                         | Key                                              | text                    |
| 1     | `version`                     | Version, Requirement, Fit                        | bindings                |
| 1     | `dependency`, `replacement`   | Dependency, Replacement                          | text, bindings          |
| 1     | `workspace`                   | Pattern, Members, Workspace                      | bindings                |
| 1     | `manifest`                    | Layout, Manifest                                 | bindings                |
| 1     | `alias`                       | Location, File, Alias, Coverage, Settings        | bindings                |
| 2     | `json`, `toml`                | Document, Value, Root, Item                      | text, key               |
| 3     | `pack`                        | Pack                                             | text, bindings, alias   |
| 4     | `guest`                       | the guest                                        | pack, text, bindings    |

Every arrow points down a row; none points along one, and within a module none points back. The places a circle
could hide:

- `Manifest` holds a `Workspace`; a `Workspace` holds no package. Its members are patterns, not packages, so nothing
  in it knows what uses it.
- No record asks the `Pack` that compares versions: whether a dependency takes a member, and whether a replacement
  holds, the linter decides with the pack's `fits`, so `Pack` stays above and the records below.
- A `Replacement` is made of a `Dependency`, and no dependency knows its replacement.
- The readers and the answers do not know each other: a pack (outside this crate) reads with one and builds the
  other. `Pack` itself uses no reader.
- The bindings are made together, the records with the `Guest` trait they are sent through, and so live under
  `guest`; but the records need nothing of this crate, and `guest.rs`, the one that implements `Guest`, is the
  last row. Nothing below it knows it is run.

All stay one crate: every pack needs every layer, and no part has a user of its own.

## 4. The main flows

The linter asks one question of the guest:

```
guest.manifest(text, above)      -> pack.manifest(Text(text), above as Texts)      -- or "there is no manifest to read"
guest.workspace(text)            -> pack.workspace(Text(text))                     -- or "this manager has no such file"
guest.alias-file(name, text)     -> pack.alias_file(name, Text(text))              -- or "nothing here has such names"
guest.fits(version?, requirement) -> pack.fits(version, requirement)               -- or Unknown
an error is sent as its text, every cause after the outermost; the linter puts the file's path before it
```

A pack reads a TOML manifest (Cargo, in its concepts only):

```
root     = toml.Root.read(text).item                  -- a fault: an error, causes outermost first
package  = Manifest.named(root.at([package, name]).text)
package.version = Version.written(root.at([package, version]).text) or Unsaid
for key, entry in root.at([dependencies]).entries:
    package.dependencies.add(dependency(key, entry))
if root.at([workspace]) is said:
    patterns = root.at([workspace, members]).texts as Pattern.Include
             + root.at([workspace, exclude]).texts as Pattern.Exclude
    package.workspace = Workspace.of(Members.of(patterns))
for source, table in root.at([patch]).entries:
    for key, entry in table.entries:
        package.replacements.add(Replacement.of(dependency(key, entry)))
return package

dependency(key, entry):
    renamed    = entry.at([package]).text
    dependency = Dependency.on(renamed or key.name, key.line)
    if renamed is said: dependency.called = Name.Given(key.name)
    value      = entry if entry.text is said, else entry.at([version])
    dependency.requirement =
        Requirement.written(value.text) or Unsaid     if entry.at([workspace]) is true   -- it has one from above
        Requirement.written(value.text) or Unknown    else                               -- none is any version
    return dependency
```

A key said twice in JSON:

```
value = json.Document.strict(text).root               -- { "c": "1", "d": "2", "c": "3" }
value.entries                                         -- d (its line), c (the line of the second c)
value.at("c").text                                    -- 3
```

Whether a workspace member is used for what another member needs (the linter):

```
fit = pack.fits(member.version, dependency.requirement)    -- Unknown where either is not Said
use = fit and workspace.linking                            -- WhenFits is yes, Never no, Unknown not known
```

Whom replacements are for (the linter):

```
package.replacements                                  -- for that package alone; of a root, for every member
package.workspace.replacements                        -- for every member of the workspace it is the root of
workspace.replacements                                -- of a workspace file: for every member
for each member of a workspace whose reach is Workspace:
    member.replacements are for every member          -- Go
```

## 5. Where the cases differ

- **Packs.** All share the four questions, the answers' records, their makers and defaults, the readers and the
  guest. Each differs in the files it reads and what it finds there. One more manager is one more `Pack`: it
  answers the questions its manager has, and leaves the others to the defaults. Nothing here changes for it.
- **Formats.** JSON, JSON with comments and TOML share `Text`, `Key` and `Line`; each has its own grammar and its
  own way to find a value (`at(name)` or `at(steps)`). One more format is one more module beside them, using the
  same three; no other module changes. The two readers' types have names of their own (`toml::Root` and
  `toml::Item`, not a second `Document` and `Value`): in one crate one name is one type.
- **Answers not given.** Each question has one default, written once in `Pack`.
- **Kinds within an answer.** `Version`, `Requirement`, `Name`, `Purpose`, `Source`, `Linking`, `Offers`,
  `Reach`, `Visibility`, `Parent`, `Location`, `File` and `Fit` are each one closed set of kinds, chosen once in
  `package.wit`. One more kind is one more case there, and only those who decide by it, the packs that say it
  and the linter that reads it, learn it.

There is no fixpoint here: every answer is read from the texts given, once, and nothing is resolved across
packages; which packages are a workspace's members, what they inherit, and what that makes of their replacements,
is the linter's. Comparing versions, reading YAML or XML, a TOML key with a dot found by a path, the line of a
value, and JSON looser than JSON with comments are not here, since nobody asks for them.

## Where the code departs from the first design, and why

- **One vocabulary.** The design had the crate's own types, encoded by the module into the contract's. Every
  answer was then said twice, in words that crossed; the contract now takes the crate's words, so the records
  are the types and the translation is gone. Their declarations are generated in `guest/bindings.rs`; each
  record's makers and defaults are in the file named for it, which re-exports it, so that its path is the file
  a reader opens.
- **No `Why`.** The design gave every "not known" a reason. The contract carries none, and nobody reads one: the
  linter's own unknowns have none either.
- **No `File`, `Error` or `Refusal`.** A pack is given the `Text`, and for an alias file the file's name, which is all
  it asks of a file. An error is an `anyhow` error, sent as its text; since the linter only has that text, a
  refusal is its sentence in the default and not a type the linter could not tell from a broken file.
- **No `Path` type.** Paths and globs are text in the records; what they are from is said where it varies
  (`Location`).
- **`Version` is said, unsaid or not known**, as a `Requirement` is: Cargo's `version.workspace = true`, Maven's
  `${…}` and .NET's `$(…)` are not known, and a replacement may replace one version (Go). The design's
  `Requirement.fit` and `Linking.decide` are the linter's: it alone has both versions and the linking, and asks
  the pack's `fits`. The design's `Linking::Always` is no kind: a manager that always links (Go, pub, Composer)
  answers `fits` with yes.
- **A `Dependency`'s name is a `Name`**, its source can be a `Member`, `Linked`, an `Address` or `Inherited` by
  name, and the linter may say it is `Unknown`, as managers need. Who it was inherited from is the linter's to
  fill in (`inherited`).
- **A `Replacement`** holds the `Version` it replaces and whether it is taken only where it fits (Cargo's
  `[patch]`), and what it replaces is its `by`'s package; the design's `replaced` and `replaces(package)` are
  the linter's question.
- **Offers are by name**, as members ask for them (Cargo's `workspace = true`, npm's catalogs), and may be partial
  rather than not known: what is said here is still offered.
- **A `Manifest`** inherits from a `Parent`, not a path: the nearest workspace, a manifest at a `Place` whose
  package must be the one named, or something elsewhere. Its `Visibility` has four kinds, as Node, Go and .NET
  differ. The design's `replace` and `root_of`, which moved a root's replacements into its workspace, are gone
  with the requirement that asked for them: the linter already gives them to every member.
- **What an alias file says is its `Settings`**, as tsconfig and Foundry say it: the files it extends and refers
  to, each by the names it may have, a base, aliases whose targets may be from the asking file, and a coverage of
  files and globs. The design called it a `Mapping`; one word, alias, is said for these files from the contract
  (`interface aliases`, `world aliaser`, `alias-file`) to packaging, and `alias::File` already names another
  alias file, so the record of what one says is `Settings`, as packaging's requirements call it. A path written
  from the writer's directory is `Location::Writer`, which pairs with `Asker`. The design's `Alias` had a line
  and its `Coverage` patterns; no caller asks for either.
- **The readers' names**: `json::Document::jsonc`, not `settings`, names its grammar; TOML's are `Root` and
  `Item`, since one crate has one type of a name.
