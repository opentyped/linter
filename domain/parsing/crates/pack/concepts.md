# Pack: concepts

A pack is one package manager taught to the linter. This crate holds what every pack shares: the texts it is given,
the answers it gives, what those answers are when it says nothing, the readers of JSON and TOML, and the module the
linter runs. Each pack is a kind of `Pack`, and says only what is its own manager's.

## 1. The concepts

### Primitive values

- **`Line`**: a line number in a text, counted from 1.
- **`Text`**: the content of a file, without a byte order mark at its start. It alone strips the mark, once, when it
  is made, and it alone knows where its lines start. Holds the content and the line starts. Asked: `content`;
  `line_of(byte place) -> Line` (by line feeds; a place past the end is on the last line). Byte places count in the
  content without the mark, which is the content every reader parses.
- **`Path`**: a path, `/`-separated, relative to the directory of the file asked about. Holds the path as text. It
  has this one meaning everywhere: in a `File`, a source, a layout, an alias, an `extends`, an inheritance. A pack
  turns a path written relative to anything else (tsconfig's `baseUrl`, Cargo's `workspace = "../.."`) into this.
- **`Pattern`**: a glob that takes files or directories in or leaves them out. Holds the glob and whether it
  excludes. Made by `include(glob)`, `exclude(glob)`, or `written(text)`, where a leading `!` excludes.
- **`Key`**: a key of a JSON object or TOML table as written. Holds its name and the `Line` it is on.
- **`File`**: a file the linter gives a pack. Holds its `Path` and its `Text`. The file asked about has its own name
  as its path (`package.json`); a manifest above it has its place from there (`../../package.json`). Asked: `name`
  (the last step of its path), which is how a pack tells `tsconfig.json` from `remappings.txt`.
- **`Why`**: the reason something is not known, as a sentence. Every "not known" holds one.
- **`Refusal`**: a question a pack has no answer to, because the linter should not have asked it: `NoSuchFile`
  ("this manager has no such file"), `NoNames` ("nothing here has such names"), `NoManifest` ("there is no manifest
  to read"). It alone says its sentence.
- **`Error`**: why a question about a file has no answer. One of `Unreadable(causes)`, the causes outermost first,
  or `Refused(Refusal)`. It alone says itself: the causes joined by `: ` ("invalid table header: expected `]` at
  line 3"). Asked: `within(cause)` puts a cause in front; the linter uses it to put the file's path before the rest.

### Versions

- **`Version`**: the version a package says it is, as written. Holds the text, blanks around it removed, never
  empty. Made only by `written(text?) -> Version?`: `" 1.2.0 "` is `1.2.0`; `""` or nothing is no version.
- **`Range`**: the versions a dependency accepts, as written (`^1.2`, `>=1, <2`). Holds the text, made as a
  `Version` is: `written(text?) -> Range?`, blanks around it removed, empty or missing is no range. This crate never
  compares a version with a range: that is each pack's, by its manager's rules.
- **`Fit`**: whether a version is in a range: `Yes`, `No` or `Unknown(Why)`.
- **`Requirement`**: what a dependency needs of its package's version: `Unsaid` (the default), `Said(Range)`, or
  `Unknown(Why)`. A reader never gives `Unknown`: only a pack does, as Cargo does of a version that is not text. It
  alone answers `fit(compare: Range -> Fit) -> Fit`: `Unsaid` is `Yes`, since nothing is asked of the version;
  `Said` is what `compare` answers of its range; `Unknown` is not known, with its reason.

### Dependencies

- **`Purpose`**: what a dependency is for: `Use`, `Build`, `Development`, `Peer` or `Indirect`.
- **`Source`**: where a dependency's package comes from: `Registry` (the default), `Local(Path)` or
  `Repository(url)`.
- **`Dependency`**: a package a manifest names as needed, at a line. Holds `package` (the package's name), `called`
  (the name code calls it by), `Line`, `Requirement`, `Purpose?` (none until the pack says), `optional`, `Source`,
  `inherited` (taken from the workspace its package inherits from). Made by `on(package, line)` with every default:
  called by the package's name, `Unsaid`, no purpose, not optional, `Registry`, not inherited. Asked: `is_renamed`
  (`called` is not `package`: Cargo's `foo = { package = "bar" }`).
- **`Replacement`**: a package put in place of another wherever it is needed. Holds `replaced` (the name of the
  package replaced) and `by` (the `Dependency` used in its place, with its line: npm's `"foo": "1.0.0"` is `foo` by
  `foo` at `1.0.0`; Go's `replace a => b v1.2.0` is `a` by `b` at `v1.2.0`). Made by `of(replaced, by)`. It alone
  answers `replaces(package) -> bool`: true for every version of the package replaced, whether or not that version
  fits what is needed.

### Workspaces

- **`Members`**: which directories a workspace has as packages. Holds whether its own directory is one, and the
  `Pattern`s in order. Made by `of(patterns)`: its own directory is a member, before the patterns. A pack whose
  manager says otherwise asks `without_own()` (`go.work` has only what `use` names). Matching patterns to
  directories is the linter's: a pack never sees the disk.
- **`Linking`**: when a workspace uses its own member for what another member needs: `WhenFits` (the default),
  `Always` (Go's workspace), `Never`, or `Unknown(Why)` (pnpm's `linkWorkspacePackages`, set where the pack cannot
  read). It alone answers `decide(Fit) -> Fit`: `WhenFits` passes the fit on, `Always` is yes, `Never` is no,
  `Unknown` is not known, with its reason.
- **`Offer`**: what a workspace offers its members to inherit: `Known(Dependency*)` or `Unknown(Why)`. Default:
  known and empty.
- **`Reach`**: whom a member's replacements are for: `Own` (that member alone, the default) or `Shared` (every
  member, as Go's workspace).
- **`Workspace`**: packages developed together. Holds `Members`, `Linking`, `Offer`, `replacements` (its own
  `Replacement`s, in order, each for every member), and the `Reach` of its members' replacements. Made by
  `of(members)` with every default: it offers nothing and replaces nothing. One concept for both places it is said:
  a workspace file (`go.work`, `pnpm-workspace.yaml`) and a manifest that is a workspace root.

### Packages

- **`Layout`**: where a package's code is: source roots, programs and entry points, each a list of `Path`; all
  empty unless the pack says.
- **`Visibility`**: what code of a package can reach: `Declared` (only what it needs, the default) or `Installed`
  (also what is installed in directories above, as Node's `node_modules`).
- **`Package`**: what a manifest says. Holds: `name?`, `called?` (the name code calls it by; Cargo's `[lib] name`),
  `Version?`, `Layout`, `dependencies` (`Dependency`s, in the order written), `replacements` (its own
  `Replacement`s, in order, for itself alone), `inherits?` (the `Path` of the manifest whose workspace it inherits
  from), `workspace?` (the `Workspace` it is the root of), `Visibility`. Made by `named(name?)`: called by its name;
  no version, layout, dependency or replacement; inherits from none and is the root of none; `Declared`.
  What it replaces goes with the workspace it is the root of, if it is one, and else with itself: it alone answers
  `replace(replacement)`, which adds to its workspace's replacements if it is a root and to its own otherwise; and
  `root_of(workspace)`, which makes it a root and moves its own replacements so far into that workspace (Cargo's
  `[patch]` in a root is for every member; `overrides` in a root `package.json` are for the whole tree). The
  workspace it inherits from is not the one it says: a member's replacements stay its own, unless that workspace's
  `Reach` is `Shared`, which the linter applies, since it alone knows which packages are members.

### Names for paths

- **`Alias`**: a name a file gives to paths. Holds the name (`@app/*`, `@oz/`, `#util`), its target `Path`s in
  order, and the `Line` it is written on.
- **`Coverage`**: which files a names file is for, as `Pattern`s in order. Made by `everything()` (the default: all
  under the directory of the file, `include("**")`) or `of(patterns)`.
- **`Mapping`**: what a file says of names for paths. Holds its `Alias`es in the order written, the `Path`s of the
  files it extends in order, and its `Coverage`. Made by `empty()`: no alias, extends nothing, covers everything.

### Readers

- **`json::Document`**: a JSON text, read. Made by `strict(Text) -> Document or Error` (as npm and Composer read:
  no comments, trailing commas, unquoted keys, single quotes, hexadecimal, leading `+`, bare `.5`, `NaN`,
  `Infinity`) or `settings(Text) -> Document or Error` (as TypeScript reads `tsconfig.json`: the same, with comments
  and trailing commas). Two makers, not one with a mode: each is a grammar. In both an empty text is an error.
  Escapes are decoded, a surrogate pair as one character; a lone surrogate is an error, since it is no character.
  Asked: `root -> json::Value`.
- **`json::Value`**: a value in a JSON document. Asked: `text?` (only of a string: `"version": 1` gives none),
  `keys` (of an object, each `Key` once, where its last stands, with the line of that last; empty for anything
  else), `at(name) -> Value?` (the last of a key said twice), `items` (of a list, in order; empty for anything else).
- **`toml::Document`**: a TOML text, read. Made by `read(Text) -> Document or Error`. Asked: `root -> toml::Value`.
- **`toml::Value`**: a value in a TOML document. Asked: `at(steps) -> Value?` (a path of keys, as `[package,
  version]`; a step on what is not a table finds nothing), `text?` (only of a string), `texts` (the strings of a
  list, in order: `["a", 1]` is `a`; empty for anything else), `keys` (of a table, each `Key` with its line; empty
  for anything else).

Both readers stand on a parser library that gives the byte place of each key and of each fault; the reader turns a
place into a `Line` through the `Text`, and a fault into `Error::Unreadable` whose causes are the library's,
outermost first.

### The pack and its module

- **`Pack`**: one package manager as the linter knows it. It alone answers the four questions, each from the files
  given. A pack answers those its manager has; each other one is answered for it, once, here:

  | Question                       | Answer                   | Given for a pack that does not answer                  |
  |--------------------------------|--------------------------|--------------------------------------------------------|
  | `manifest(file, above)`        | `Package`, or `Error`    | `Refused(NoManifest)`                                  |
  | `workspace(file)`              | `Workspace`, or `Error`  | `Refused(NoSuchFile)`                                  |
  | `names(file)`                  | `Mapping`, or `Error`    | `Refused(NoNames)`                                     |
  | `fits(version?, range)`        | `Fit`                    | `Unknown("this manager's versions are not compared")`  |

  `file` is a `File`; `above` are the `File`s of the manifests it is under, nearest first, as the linter found them.
- **`Module`**: the sandboxed module the linter runs, made of one `Pack`. It is given texts, never the disk or the
  network. It has four entry points, one per question and no fifth: each decodes what the linter gives, asks its
  pack, and encodes the answer. The linter and the module share this crate's types and one encoding of them, the
  same for all four questions. It is the only concept that knows the sandbox's boundary.

## 2. From the smaller to the larger

```
Module ── Pack ──answers──▶ Package │ Workspace │ Mapping │ Fit │ Error
Package
├── name?, called?, Version?, inherits: Path?, Visibility
├── Layout ── Path*
├── Dependency* ── Line, Requirement(Range | Why), Purpose?, Source(Path), optional, inherited
├── Replacement* ── replaced, by: Dependency
└── Workspace?
    ├── Members ── Pattern*
    ├── Linking ── Fit, Why
    ├── Offer ── Dependency* | Why
    ├── Replacement*
    └── Reach
Mapping ── Alias* ── Path*, Line;  extends: Path*;  Coverage ── Pattern*
Requirement ── Range, Fit, Why;  Fit ── Why
Error ── causes | Refusal
File ── Path, Text ── Line
json::Document, toml::Document ── Value ── Key ── Line;  from Text;  fail with Error
```

## 3. The order

What each concept needs:

| Concept                              | Needs                                                            |
|--------------------------------------|------------------------------------------------------------------|
| Line, Path, Pattern, Why, Refusal    | nothing                                                          |
| Text, Key                            | Line                                                             |
| File                                 | Path, Text                                                       |
| Error                                | Refusal                                                          |
| Version, Range                       | nothing                                                          |
| Fit                                  | Why                                                              |
| Requirement                          | Range, Fit, Why                                                  |
| json/toml Document, Value            | Text, Key, Error                                                 |
| Alias                                | Path, Line                                                       |
| Coverage                             | Pattern                                                          |
| Mapping                              | Alias, Path, Coverage                                            |
| Purpose                              | nothing                                                          |
| Source                               | Path                                                             |
| Dependency                           | Line, Requirement, Purpose, Source                               |
| Replacement                          | Dependency                                                       |
| Members                              | Pattern                                                          |
| Linking                              | Fit, Why                                                         |
| Offer                                | Dependency, Why                                                  |
| Reach                                | nothing                                                          |
| Workspace                            | Members, Linking, Offer, Replacement, Reach                      |
| Layout                               | Path                                                             |
| Visibility                           | nothing                                                          |
| Package                              | Version, Layout, Dependency, Replacement, Path, Workspace, Visibility |
| Pack                                 | File, Package, Workspace, Mapping, Version, Range, Fit, Error, Refusal |
| Module                               | Pack                                                             |

The modules, each using only those in rows above it:

| Layer | Module         | Concepts                                              | Uses                                              |
|-------|----------------|-------------------------------------------------------|---------------------------------------------------|
| 0     | `text`         | Line, Text, Key, Path, Pattern, File                  | nothing                                           |
| 0     | `reason`       | Why, Refusal, Error                                   | nothing                                           |
| 1     | `version`      | Version, Range, Fit, Requirement                      | reason                                            |
| 1     | `json`, `toml` | Document, Value                                       | text, reason                                      |
| 1     | `mapping`      | Alias, Coverage, Mapping                              | text                                              |
| 2     | `dependency`   | Purpose, Source, Dependency, Replacement              | text, version                                     |
| 3     | `workspace`    | Members, Linking, Offer, Reach, Workspace             | text, reason, version, dependency                 |
| 4     | `package`      | Layout, Visibility, Package                           | text, version, dependency, workspace              |
| 5     | `pack`         | Pack                                                  | text, reason, version, mapping, package, workspace |
| 6     | `module`       | Module                                                | pack                                              |

Every arrow points down a row; none points along one, and within a module none points back. The places a circle
could hide:

- `Package` holds a `Workspace`; a `Workspace` holds no package. Its members are patterns, not packages, so nothing
  in it knows what uses it.
- `Requirement.fit` and `Linking.decide` take a range comparison and a `Fit`; neither asks the `Pack` that compares.
  The pack's `fits` is handed in by whoever asks, so `Pack` stays above and `version` and `workspace` below.
- A `Replacement` is made of a `Dependency`, and no dependency knows its replacement.
- The readers and the answers do not know each other: a pack (outside this crate) reads with one and builds the
  other. `Pack` itself uses no reader.
- `Module` is the only one that knows the sandbox; nothing below knows it is run.

Each row is a module of its own; `json` and `toml` are one each. All stay one crate: every pack needs every layer,
and no part has a user of its own.

## 4. The main flows

The linter asks one question of the module:

```
module.manifest(encoded file, above)  -> encode(pack.manifest(file, above))     -- or Refused(NoManifest)
module.workspace(encoded file)        -> encode(pack.workspace(file))           -- or Refused(NoSuchFile)
module.names(encoded file)            -> encode(pack.names(file))               -- or Refused(NoNames)
module.fits(encoded version?, range)  -> encode(pack.fits(version, range))      -- or Unknown(why)
the linter, on an Error:  error.within(file's path on disk)
```

A pack reads a TOML manifest (Cargo, in its concepts only):

```
document = toml.read(file.text)                       -- a fault: Error, causes outermost first
root     = document.root
package  = Package.named(root.at([package, name]).text)
package.version = Version.written(root.at([package, version]).text)
for key in root.at([dependencies]).keys:
    package.dependencies.add(dependency(root.at([dependencies, key.name]), key))
if root.at([workspace]) is said:
    patterns = root.at([workspace, members]).texts as Pattern.include
             + root.at([workspace, exclude]).texts as Pattern.exclude
    package.root_of(Workspace.of(Members.of(patterns)))
for source in root.at([patch]).keys:
    for key in root.at([patch, source.name]).keys:
        package.replace(Replacement.of(key.name, dependency(root.at([patch, source.name, key.name]), key)))
return package

dependency(entry, key):
    renamed    = entry.at([package]).text
    dependency = Dependency.on(renamed or key.name, key.line)
    if renamed is said: dependency.called = key.name
    value      = entry if entry.text is said, else entry.at([version])
    dependency.requirement =
        Unsaid                                if value is none
        Unknown("the version is not text")    if value.text is none
        Unsaid                                if Range.written(value.text) is none   -- `""`
        Said(Range.written(value.text))       else
    return dependency
```

A key said twice in JSON:

```
value = json.strict(text).root                        -- { "c": "1", "d": "2", "c": "3" }
value.keys                                            -- d (its line), c (the line of the second c)
value.at("c").text                                    -- 3
```

Whether a workspace member is used for what another member needs (the linter):

```
fit = dependency.requirement.fit(range -> pack.fits(member.version, range))
use = workspace.linking.decide(fit)
```

Whom replacements are for (the linter):

```
package.replacements                                  -- for that package alone
package.workspace.replacements                        -- for every member of the workspace it is the root of
workspace.replacements                                -- of a workspace file: for every member
for each member of a workspace whose reach is Shared:
    member.replacements are for every member          -- Go
```

## 5. Where the cases differ

- **Packs.** All share the four questions, the answers' types, their defaults, the readers and `Module`. Each
  differs in the files it reads and what it finds there. One more manager is one more `Pack`: it answers the
  questions its manager has, and leaves the others to the defaults. Nothing here changes for it.
- **Formats.** JSON, settings JSON and TOML share `Text`, `Key`, `Line` and `Error`; each has its own grammar and its
  own way to find a value (`at(name)` or `at(steps)`). One more format is one more module beside them, using the same
  four; no other module changes.
- **Answers not given.** Each question has one default, written once in `Pack`. A refusal is a `Refusal`, so the
  linter can tell a question that was a mistake from a file that is broken.
- **Kinds within an answer.** `Requirement`, `Purpose`, `Source`, `Linking`, `Offer`, `Reach`, `Visibility` and
  `Fit` are each one closed set of kinds, chosen once. One more kind is one more case of that set, and only those
  who decide by it (as `Requirement.fit` and `Linking.decide`) learn it.

There is no fixpoint here: every answer is read from the texts given, once, and nothing is resolved across
packages; which packages are a workspace's members, and what that makes of their replacements, is the linter's.
Comparing versions, reading YAML or XML, a TOML key with a dot found by a path, the line of a value, and JSON looser
than settings JSON are not here, since nobody asks for them.
