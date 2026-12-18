# Concepts

The manifest crate reads the files that package managers read. It says what packages there are, which ones are
worked on together, where each thing a package needs comes from, and what names the project's settings give
its own files. Only a `Pack` knows a format. Everything else here is about packages in general.

What a pack answers is the contract of `package.wit`: its records (`Package`, `Dependency`, `Source`,
`Requirement`, `Replacement`, `Workspace`, `Mapping`, `Location`, …) are the crate's public values, because the
graph and the host read them as they are. The concepts below are built around them. Where the design wanted values
of its own in their place (an `Origin` apart from a `Source`, a `Declaration` apart from a `Dependency`, a reason
in every Unknown), the code keeps the contract's, and says so under Decided.

## 1. The concepts

### Values

- **Answer**: a yes-or-no question's answer, `Yes | No | Unknown`. Whether a version fits, whether a replacement
  holds and whether a manager links members are Answers. Asked: `and(other)`, `No` when either is `No`, else
  `Unknown` when either is, else `Yes`. It carries no reason: nobody reads one (see Decided).
- **Path**: a text from the project's root, with `.` and `..` followed by `word::path` (`along`, `parent`,
  `within`, `above`, `join`), as everywhere in the repository. There is no type of its own.
- **Glob** (`glob.rs`): a pattern over paths, `*` within one directory and `**` any number of them. Read from its
  text (`FromStr`), which refuses what is no glob. Asked: `matches(path)`, `text()`.
- **Location** (`location.rs`): a path an alias file writes, as written: `Writer { directory, text } |
  Asker(text)` (`${configDir}`). Asked: `at(asker)`, from the writer's directory or the asking file's;
  `from(base, asker)`, the same with a writer's text taken from `base`.
- **Pattern** (`pattern.rs`): a name with at most one `*`. Asked: `fit(text)` gives a **Fit**: how much of the
  text it fixes before its `*` (all of it, without one) and what the `*` stands for.
- **Lead** (`lead.rs`): where a name leads, `To(paths, never none) | Nowhere`. **Mapping** (`mapping.rs`): a
  Pattern and its Lead. **Mappings** (`mappings.rs`): a list of them. Asked: `lead(text)`, the Lead of the one
  that fixes most of the text with the capture put for `*`, the first on a tie, or none.
- **Name**, **Import**, **Version**, **Requirement**, **Purpose**, **Visibility**, **Reach**, **Line**: the
  contract's texts and enums, passed on.
  **Family**: `lang::Language::family()`.

### From outside

- **Project** (`project.rs`, public): the root and its files, sorted, without those that are not read. Asked:
  `has(path)`, `find_named(Pattern)` (the files whose name fits it), `text(path)`, which replaces bytes that are
  not UTF-8 and fails naming the file.
- A failure is an `anyhow` error whose context names the file. Nobody acts on a kind of failure, so there is no
  `Failure` type.

### What one file says

- **contract** (`contract.rs`): what a pack answers, made whole here. `root(manifest, directory)` makes the
  paths a manifest writes from the root: its source and program directories, the directories of what it needs
  and takes instead, and those of its workspace. Its entries and its parent stay as written: they are followed
  where they are asked (Exports, ManifestMap). `root_workspace` does the same for a workspace; `stated` gives
  every Dependency a manifest states, what it needs and the `by` of what it takes instead.
  Of the contract's values, a dependency's **Name** (`name.rs`) gives its `text` where code calls it by one, and
  a workspace's **Offers** (`offers.rs`) are iterated, known or partial, and say whether they are whole.
- **Members** (`members.rs`): a workspace's globs in order, each including or excluding, its own directory first
  when it is one. Asked:
  `takes(manifest path, directory)`: the last glob that is the path written as it is, or matches the
  directory, decides; with none, no.
- **Workspace** (`workspace.rs`, public): packages worked on together, as one file declares them: a manifest
  that says so, or a workspace file. Holds its language, its file's path, what it says (`says`, from the root)
  and its Members. Made by `read(project, pack, path)` for a workspace file and by `new` for a manifest's.
  Asked: `directory`, `takes(manifest path)`.
- **Exports** (`exports.rs`): the names a package offers after its own, as Mappings, longest first, and
  whether it is closed (an entry leads nowhere). Asked: `lead(subname)`, `is_closed`.
- **ManifestMap** (`manifests.rs`): what each manifest of one family says, by its path, in file order, and the
  family's first language. Made by `read(project, pack)`. Asked: `get(path)`; `above(path)`, the manifests it
  names as parents by their place, nearest first, as far as they are here and none comes again; `workspaces()`,
  those its manifests declare; `speaks(workspace)`; `in_directory(dir)`; `find_by_name(name)`;
  `map(change)`; and it is iterated.
- **Coverage** (`coverage.rs`): the files an alias file speaks for: `files`, `include`, `exclude`. Asked:
  `covers(directory, path)`.
- **Config** (`config.rs`): what holds for the files below one alias file, after what it extends, every path
  from the root: its directory, `base`, `names` (Mappings), its Coverage, and the Configs it refers to, each
  with none of its own. A **Layer** is one file of those it takes from: its path and the `Mapping` the pack
  read. Made by `read(pack, project, packages, path)`. Asked: `speakers(file)`, `paths(text)`.

### Packs

- **Pack** (`pack.rs`, public): one package manager's module, loaded for a language (`load(engine, wasm,
  language)`, which refuses what is no pack), the only thing that knows its format. It is given texts, and
  the caller names the file a failure is of. Asked: `manifest(text, texts above)`,
  `workspace(text)`, `fits(version, needed)` → Answer, `mapping(file name, text)` → Mapping, the empty one where
  it reads no alias files. Also what its language calls its files: `manifests()`, `workspaces()` (Patterns,
  when it has them) and `kinds()`, the kinds of alias files in order, each a list of names where one stands for
  the next. Its store runs with a **Wasi** that reaches nothing.

### The project read

- **Ancestry** (`ancestry.rs`): the workspaces a manifest may inherit from, nearest first, and whether that is
  all (`whole`). Made by `of(path, manifests, workspaces)`. Asked: `inherit(manifest, workspaces)`, the
  manifest with what it states filled in from the offers; `workspaces()`.
- **Membership** (`membership.rs`): which of a family's manifests are members of which workspaces. Made by
  `of(manifests, workspaces)`. Asked: `workspaces_of(path)`, `beside(path, other)`, `links(path)` → Answer,
  `replacements(path)` (those in force, in order), `manifests()`.

### Packages

- **Package** (`package.rs`, public): one manifest of one family, with where each of its dependencies comes
  from. Holds its language, its manifest's path, its manifest (what it needs resolved, what it inherits filled
  in), the workspaces it may inherit from (`inherits`), its Exports, the workspaces it is a member of, and
  whether those link (`links`). Asked: `directory`, `offered(subname)`, `is_closed`, `called`, `calls_so`,
  `program(file)`, `is_beside(other)`, `speaks(language)`, `holds(path)`.
- **Packages** (`packages.rs`, public): every package, every workspace, and the Settings of each family. Made by
  `read(project, packs)`.

### Names

- **Settings** (`settings.rs`, public): the Configs one pack's alias files hold, for each kind in order, by
  directory. Asked: `find(file, text, find)`, where `find` says what is at a path.

### Processes

`Packages::read` reads the project; `resolve` (`resolve.rs`) finds where one stated Dependency is taken from;
`Settings::find` finds what a text names.

## 2. How the smaller make the larger

```
Packages::read ─┬─ Package ─┬─ Package (contract) ── Dependency, Replacement, Workspace, Layout
                │           ├─ Exports ── Mappings ── Mapping ── Pattern, Lead
                │           ├─ Ancestry, Membership ── Answer
                │           └─ Language
                ├─ Workspace ── Members ── Glob
                └─ Settings ── Config ─┬─ Mappings, Coverage ── Glob
                                       └─ Layer ── Mapping, Location
built from: Project, Pack
through:    ManifestMap, Ancestry, Membership, resolve, contract
```

## 3. The order

| Layer | Concepts | Module |
|---|---|---|
| 0 values | Answer · Glob, Location · Pattern, Lead, Mapping, Mappings | `answer`, `glob`, `location`, `pattern`, `lead`, `mapping`, `mappings` |
| 1 from outside | Project | `project` |
| 2 packs | Pack, Wasi, the contract | `pack`, `contract` |
| 3 what a file says | Members, Workspace, Exports, ManifestMap, Coverage | `members`, `workspace`, `exports`, `manifests`, `coverage` |
| 4 the project read | Ancestry, Membership | `ancestry`, `membership` |
| 5 packages | `resolve`, Package | `resolve`, `package` |
| 6 names | Config, Layer, Settings | `config`, `settings` |
| 7 the whole | Packages | `packages` |

Each module uses only those of its own layer before it and of lower layers; there is no circle between files.
The design put the Pack above what a file says and the contract's records among the values: the records are
the Pack's answers, so they come with it, and what a file says is made from them. The circles the design names
are broken as it says: Workspace knows nothing of manifests (Membership is above both); a manifest is read
twice, alone and then with its parents' texts; inheriting is Ancestry's; resolving asks the ManifestMap and
Membership, and a Package is made from their answers; a replacement's source by name is found without
replacing; Settings ask Packages, never the other way; the Project knows only paths and names.

## 4. Main flows

```
Packages::read(project, packs):
  for each family, its first pack:
    manifests  = ManifestMap::read(project, pack)
    workspaces += manifests.workspaces(), then Workspace::read of each workspace file
    packages   += packages(manifests, workspaces, pack)
  settings = for each family's pack: Settings::read(pack, project, packages)

ManifestMap::read(project, pack):
  texts = the files pack.manifests() names
  alone = each read with no texts above, made from the root
  each: above = alone.above(path); none → alone's; else read again with their texts, nearest first

ManifestMap::above(path):                       -- ends: each manifest is taken once
  follow Parent::At while the manifest there (or of the same file name in that directory, its name and
  version agreeing) is here, is not path, and was not taken

packages(manifests, workspaces, pack):
  inherited  = each manifest, Ancestry::of(it).inherit(it)
  membership = Membership::of(inherited, workspaces)
  each: every stated Dependency resolved; Package::new(it, Ancestry::of(it), membership)

Ancestry::of(path):
  chain = path, then manifests.above(path)
  workspaces = the one each of chain is, in chain order
  the last's parent: Nearest → the workspaces of the family in the deepest directory above it, but its own;
                     whole only when there are some
                     At (not here, or come round again), Elsewhere → not whole;  none → whole
  not whole either when a workspace taken does not offer everything

Ancestry::inherit(d), for each stated d, offers of its workspaces in order:
  name = its inherited name, else its package
  an offer of that name → when inherited: its source, package, renaming, and the name as `inherited`;
                          when its version is unsaid: the offer's; purpose: its own, else the offer's
  none, and not whole   → an inherited source is Unknown, an unsaid version Unknown
  purpose: else Use

Membership::of(manifests, workspaces):
  for each workspace w: members = what w's globs take, and what each workspace reached from it through
  members that are workspaces takes (pathfinding's dfs_reach); each member gets w, in workspace order

Membership::replacements(m):
  none of its workspaces → its own
  D = the deepest directory of its workspaces
  → those of its workspaces in D, then those of the manifests in D, then, where one of those workspaces'
    reach is the workspace, those of every manifest beside m

resolve(d, m):
  Member or Linked → named(d)
  Registry or Unknown → the first replacement in force for d's package that holds decides:
     its source (by name: named), only a Local or an Address counts
     holds = (any version, or the one d needs written the same, or Unknown when not known)
             and, when it is taken only where it fits, the pack's fit of the version of the package in its
             directory
     Yes → that source;  Unknown → Unknown;  No → the next
  Local(x), called by its package's own name → called what the first package in x calls itself

named(d, m):  near = the manifests of d's package name beside m, far = the others
  Linked: one near → together;  none near → Registry;  else Unknown
  Member: one near, or none near and one far → its directory;  else Unknown
together(q): q's version Unknown or d's not stated → Unknown;
             pack.fits(q's version, d's).and(m's links): Yes → q's directory, No → Registry, else Unknown

Config::read(path):
  own, then what it extends, the last first, each followed by what it extends, none twice along one way
  base, files, include, exclude: each from the first that says it, at the file's directory
  names: whole from the first that has them, from base when there is one
  references: each a Config of its own, alone

Settings::find(file, text, find):
  for each kind: the Config of the nearest directory above the file that has one, else the next kind
    speakers(file): itself, when it has no references or covers the file; else the references that cover it;
                    else all of them, when it has no names; else itself
    each speaker: the first of paths(text) where find has something; they must agree, else the next kind
```

## 5. Kinds

- **Packs** are the main kind. A manager is a language with a pack whose module alone knows its format. Adding
  one is a language file and a pack; nothing here changes.
- **Source** has seven kinds, the contract's. Each is one arm of `resolve` and `named`; `Inherited` is turned
  into another by inheriting, or stays where no workspace offers it and all is known.
- **Parent** has three kinds, and a manifest may have none: each one arm of `above` or of Ancestry's end.
- **Workspace** comes from two kinds of file, which differ only in where they are read.
- **Alias kinds** are data: a list of names in the language file. Settings ask them in order.
- **Location**, **Lead**, **Answer** and Members' include or exclude are closed choices.

## Decided

- A family's pack is that of its first language that has one; a Package's language is that language. A family's
  alias files are read once, by it.
- What a pack answers is made from the root once, as it is read, but a manifest's entries and its parent, which
  are followed where they are asked.
- A manifest is read again only when it names parents by their place that are here, and only with theirs: a
  parent that is the nearest workspace gives no text (the design gave it). The second reading is taken as it
  is: one that disagrees with the first on its parent is no failure (the design's `disagree`, which today's code
  never had).
- The walk of parents stops at the nearest workspace: what that workspace's manifest inherits in turn is not
  followed (the design followed it; today's answer stays).
- `**` in a glob matches any number of segments. Include and exclude match a path itself, not what is below a
  directory they match (the design had `covers`; today's answer stays). A member glob matches the manifest's
  directory, or is the manifest's path written as it is.
- Members are those the globs take, a workspace's own manifest too when a glob takes it (the design left it
  out; today's answer stays).
- Linking, of a manifest: none of its workspaces, or any not saying it, or two that differ → Unknown; else what
  they all say.
- An offer is found by its name: an inherited name, else the package's own (the design found an unstated
  version by the offer's package; for Maven the two are one). An inherited name not offered where all is known
  stays `Inherited` (the design made it Unknown).
- A replacement names one version: it holds when that is the version needed written the same, not when the
  version needed is not known (the design made that Unknown). A fitting replacement's version is that of the
  package in its directory as written; by name, it is not known.
- A replacement by name, and every name, is found from the manifest being resolved, not from the file that
  wrote the replacement. Replacements of a workspace whose reach is the workspace are those of every manifest
  beside the one resolved.
- A path leads to a package when it is that package's directory: the first manifest of the family there.
- Offered names: the one that fixes most text before its `*` wins, then the longer name. Alias names: the one
  that fixes most wins, then the first written, as the compilers that read them do; `Mappings` rank both alike,
  and Exports put the longer first.
- What is extended or referred to is the first of the pack's candidates that is a file of the project, or under
  the package whose name leads it, the longest; nothing else is tried (the design added the referrer's
  extension and a directory's alias file; the pack gives those candidates). A relative text is asked like any
  other (the design refused it).
- No reasons are kept for what is not known, and no kinds of failure: the contract's `Source::Unknown` and
  `Linking::Unknown` have none, and nobody reads one. When the public values become the design's, they may
  come with a reader.
- The public names stay this round: `Packages` is a bag of the packages, the workspaces and a map of Settings;
  `Settings` is a map of Configs; `Workspace::says`, `Package::calls_so`, `Package::inherits` as places in the
  workspaces. They are renamed when the graph and the host are.
