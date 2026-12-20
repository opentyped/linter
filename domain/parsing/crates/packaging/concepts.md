# Concepts

The packaging crate builds a project's packages and workspaces from what its packs answer of the manifests, and
says where each thing a package needs comes from and what names the project's alias files give its own files. No
format is read here: only a `Pack` knows one. Everything else is about packages in general.

What a pack answers is the contract of `package.wit`, `opentyped:packages@0.4.0`, bound in `contract.rs` and
reached only as `contract::manifests` and `contract::aliases`: its records (`Manifest`, what a manifest says,
`Dependency`, `Source`, `Requirement`, `Replacement`, `Workspace`, `Fit`, `Settings`, `Location`, …) are the
crate's public values where the graph and the host read them as they are. The concepts below are built around them. Where the design wanted values of
its own in their place (an `Origin` apart from a `Source`, a `Declaration` apart from a `Dependency`, a reason in
every Unknown), the code keeps the contract's, and says so under Decided.

## 1. The concepts

### Values

- **Fit** (the contract's, given `and` in `contract.rs`): whether a version is one a requirement takes,
  `Yes | No | Unknown`, as a pack answers it; resolving asks the same of a replacement's version and of a
  `Linking`. Asked: `and(other)`, `No` when either is `No`, else `Unknown` when either is, else `Yes`. It carries
  no reason (see Decided).
- **Path**: a text from the project's root, with `.` and `..` followed by relative-path (`join_normalized`,
  `file_name`, `starts_with`, `ancestors`, `join`), and its directory, the root's empty, by `path::directory`. There
  is no type of its own.
- **Glob** (`path::Glob`, of the package `path`): a pattern over paths, `*` within one directory and `**` any
  number of them. Read from its text (`FromStr`), which refuses what is no glob. Asked: `matches(path)`, `as_str()`.
- **Wildcard** (`wildcard.rs`): a name with at most one `*`. Asked: `fit(text)` gives a **Match**: how much of the
  text it fixes before its `*` (all of it, without one) and what the `*` stands for.
- **Alias** and **Aliases** (`alias/aliases.rs`): a name (a Wildcard) and the paths from the root it leads to, none
  when it leads nowhere; and a list of them. Asked of the list: `paths(text)`, those of the one that fixes most of
  the text with the capture put for `*`, the first on a tie, or none when no alias is for it (which is not an
  empty list). What a package offers after its own name and what an alias file names are both Aliases.
- **alias::Path** (`alias/path.rs`): a path an alias file writes, as written, and what it is from: `Writer {
  directory, text } | Asker(text)` (`${configDir}`), made of the contract's `Location` and the writer's
  directory. Asked: `at(asker)`, from the writer's directory or the asking file's; `rebased(base, asker)`, the
  same with a writer's text taken from `base`.
- **Coverage** (`alias/coverage.rs`): the files an alias file speaks for: `files`, `include`, `exclude`. Asked:
  `covers(directory, path)`.
- **Name**, **Version**, **Requirement**, **Purpose**, **Visibility**, **Reach**, **Linking**: the contract's
  texts and enums, passed on. **Family**: `lang::Language::family()`.

### From outside

- **Listing** (`listing.rs`, public): the project's files as they are listed, sorted, without those that are not
  read, and the root they are in. Asked:
  `has(path)`, `find_by_name(Wildcard)` (the files whose name fits it), `text(path)`, which replaces bytes that are
  not UTF-8 and fails naming the file.
- A failure is an `anyhow` error whose context names the file. Nobody acts on a kind of failure, so there is no
  `Failure` type.

### Packs

- **Pack** (`pack.rs`, public): one package manager's module, loaded for a language (`load(engine, wasm,
  language)`, which refuses what is no pack), the only thing that knows its format. It holds the `packager` and,
  when the module reads alias files, the `aliaser`, as the contract's worlds are called, each bound in a module of
  that name in `contract.rs`. A module whose imports of the contract (`contract::PACKAGE`) name another
  version than `contract::VERSION` was built for another version of it, and is refused so. A module that exports
  only what `packager` names (`contract::PACKAGER`) reads no alias files; one that exports more and is not the
  aliaser was built for another contract, and is refused as one that is no pack is. It is given texts, and
  the caller names the file a failure is of. Asked: `manifest(text, texts above)`, `workspace(text)`,
  `fits(version, requirement)` → Fit, `alias_file(file name, text)` → the contract's Settings, the empty one where
  it reads no alias files. Also what its language calls its files: `manifest_name()`, `workspace_name()`
  (Wildcards, when it has them) and `alias_kinds()`, the kinds of alias files in order, each a list of names where one stands for the
  next. Its store runs with a **Wasi** that reaches nothing; an error of the runtime is `told` as one message.

### What one file says

- The contract's records, made whole here, in `contract.rs`, where they are declared: a **Manifest** makes its paths from the
  root (`root(directory)`: its source and program directories and the directories of what it takes; its entries
  and its parent stay as written, being followed where they are asked) and gives `stated()`, every Dependency it
  states: what it needs and the `by` of what it takes instead. A **Dependency** makes its own directory from the
  root; a **Name** gives its `text` where code calls the dependency by one; a workspace's **Offers** are iterated,
  known or partial, and say whether they are whole. What the crate adds to the contract's records is written
  beside them, as Fit's `and` is: a type is read whole where it is declared, and the macro declares these there.
- **Members** (in `workspace.rs`, beside the `Workspace` that has them): a workspace's globs in order, each including or excluding, its own directory first
  when it is one. Asked: `takes(manifest path, directory)`: the last glob that is the path written as it is, or
  matches the directory, decides; with none, no.
- **Workspace** (`workspace.rs`, public): packages worked on together, as one file declares them: a manifest that
  says so, or a workspace file. Holds its language, its file's path, and what the file says, taken apart and from
  the root: its Members, `linking`, `offers`, `replacements` and `reach`. Made by `read(listing, pack, path)` for a
  workspace file and by `new(language, path, record)` for either. Asked: `directory`, `takes(manifest path)`.
- **Exports** (in `package.rs`, beside the `Package` that has them): the names a package exports after its own, as Aliases, longest first, and whether it
  is closed (an entry leads nowhere). Asked: `paths(subname)`, `is_closed`.

### The project read, of one family

- **ManifestMap** (`manifests.rs`): what each manifest of one family says, by its path, in file order, and
  the family's first language. Made by `read(listing, pack)`. Asked: `get(path)`; `above(path)`, the manifests it
  names as parents by their place, nearest first, as far as they are here and none comes again; `workspaces()`,
  those its manifests declare; `is_of_family(workspace)`; `in_directory(dir)`; `find_by_name(name)`;
  `map(change)`; and it is iterated.
- **Ancestry** (`inheritance.rs`): the workspaces a manifest may inherit from, nearest first, and whether
  that is all (`whole`). Made by `of(path, manifests, workspaces)`. Asked: `inherit(manifest, workspaces)`, the
  manifest with what it states filled in from the offers; `workspaces()`.
- **Membership** (`membership.rs`): which of a family's manifests are members of which workspaces, a
  relation and nothing more. Made by `of(manifests, workspaces)`. Asked: `workspaces_of(path)`, `workspaces(path)`,
  `shares_workspace(path, other)`, `linking(path)` → Linking.
- **resolution** (`resolution.rs`): `resolve(dependency, path, manifests, membership, pack)` finds where one stated
  Dependency is taken from, and the replacements in force for a manifest where it needs them.

### The project

- **Package** (`package.rs`, public): one manifest of one family, with where each of its dependencies comes from.
  Holds its language, its manifest's path, its manifest (what it needs resolved, what it inherits filled in), the
  workspaces it may inherit from (`inherits`), its Exports, the workspaces it is a member of, and how those link
  (`linking`). Asked: `directory`, `exported(subname)`, `is_closed`, `called`, `names_dependencies`,
  `program(file)`, `shares_workspace(other)`, `is_of_family(language)`, `holds(path)`.
- **Packages** (`packages.rs`, public): the list of a project's packages. Asked: `get_by_path(path)`;
  `locate(name)`, the path a name that starts with what code calls a package is for, the longest such package
  deciding (`@org/settings/base.json` is `base.json` in the directory of `@org/settings`); it is a slice of Package
  and is iterated.
- **Workspaces** (`workspaces.rs`, public): the list of a project's workspaces, indexed by a **WorkspaceId**,
  which is what a Package names its workspaces by. Asked: `find_by_path(path)`; it is a slice and is iterated.
- **alias::File** (`alias/file.rs`): what holds for the files below one alias file, after what it extends, every
  path from the root: its directory, `base`, `aliases`, its Coverage, and the Files it refers to, each with none of
  its own. A **Part** is one file of those it is made of: its path and the Settings the pack read. Made by
  `read(listing, pack, locate, path)`, where `locate` says which path a name in a package is. Asked:
  `speakers(file)`, `paths(text)`.
- **FileMap** (in `alias/files.rs`, beside the Files made of them): the alias Files of one kind, by directory, the
  first name of the kind where a directory has several. Made by `read(listing, pack, locate, names)`. Asked:
  `nearest(path)`.
- **alias::Files** (`alias/files.rs`, public): the FileMaps one pack reads, one for each of `Pack::alias_kinds`, in
  order. Made by `read(listing, pack, locate)`. Asked: `resolve(file, text, find)`, where `find` says what is at a
  path.
- **Project** (`project.rs`, public): a project as its packs read it: its Packages, its Workspaces and the
  alias::Files of each family. Made by `read(listing, packs)`.

## 2. How the smaller make the larger

```
Project::read ─┬─ Packages ── Package ─┬─ Manifest ── Dependency, Replacement, Layout
               │                        ├─ Exports ── Aliases ── Alias ── Wildcard
               │                        ├─ WorkspaceId, Linking
               │                        └─ Language
               ├─ Workspaces ── Workspace ── Members ── Glob
               └─ alias::Files ── FileMap ── alias::File ─┬─ Aliases, Coverage ── Glob
                                                           └─ Part ── Settings, alias::Path
built from: Listing, Pack
through:    ManifestMap, Ancestry, Membership, resolution::resolve
```

## 3. The order

| Layer | Concepts | Module |
|---|---|---|
| 0 values | Wildcard · Alias, Aliases · Coverage | `wildcard`, `alias/aliases`, `alias/coverage` |
| 1 from outside | Listing | `listing` |
| 2 packs | Pack, Wasi, the contract, and Manifest's root and stated, Dependency, Name, Offers, Fit | `pack`, `contract` |
| 3 what a file says | alias::Path, alias::File, Part, FileMap, alias::Files · Members, Workspace, Workspaces | `alias/path`, `alias/file`, `alias/files`, `workspace`, `workspaces` |
| 4 the project read | ManifestMap, Ancestry, Membership | `manifests`, `inheritance`, `membership` |
| 5 resolution | `resolve` | `resolution` |
| 6 packages | Exports, Package, Packages | `package`, `packages` |
| 7 the whole | Project | `project` |

Each module uses only those of its own layer before it and of lower layers; there is no circle between files.
`alias.rs` only names what its directory holds: a parent file names its children, so what a child uses cannot be
in it. The Manifest's own, its Dependency's and Name's are in `contract.rs`, below ManifestMap, which reads
them, while Ancestry and Membership, which relate manifests to workspaces, are above it at the crate's root. The
circles the design names are broken as it says: Workspace knows nothing of manifests (Membership is above both); a
manifest is read twice, alone and then with its parents' texts; inheriting is Ancestry's; resolving asks the
ManifestMap and the Membership, and a Package is made from their answers; a replacement's source by name is found
without replacing; alias files know nothing of Packages, whose Exports are Aliases: they are given
`Packages::locate` as a function; the Listing knows only paths and names.

## 4. Main flows

```
Project::read(listing, packs):
  for each family, its first pack:
    manifests   = ManifestMap::read(listing, pack)
    workspaces += manifests.workspaces(), then Workspace::read of each workspace file
    packages   += packages(manifests, workspaces, pack)
  aliases = for each family's pack: alias::Files::read(listing, pack, packages.locate)

ManifestMap::read(listing, pack):
  texts = the files pack.manifest_name() names
  alone = each read with no texts above, made from the root
  again = each whose parents alone.above(path) are here, read again with their texts, nearest first
  the ManifestMap is alone, with again put over it

ManifestMap::above(path):                       -- ends: each manifest is taken once
  follow Parent::At while the manifest there (or of the same file name in that directory, its name and
  version agreeing) is here, is not path, and was not taken

packages(manifests, workspaces, pack):
  inherited  = each manifest, Ancestry::of(it).inherit(it)
  membership = Membership::of(inherited, workspaces)
  each: every stated Dependency resolved against inherited; Package::new(it, Ancestry::of(it), membership)

Workspace::new(language, path, record):
  members from the record's globs, at the file's directory; its offers and replacements made from the root

Ancestry::of(path):
  chain   = path, then manifests.above(path)
  nearest = when the last's parent is Nearest: the workspaces of the family in the deepest directory above
            it, but its own; else none
  workspaces = the one each of chain is, in chain order, then nearest
  whole   = (Nearest → some nearest; At or Elsewhere → no; none → yes) and every one taken offers everything

Ancestry::inherit(d), for each stated d, offers of its workspaces in order:
  name = its inherited name, else its package
  an offer of that name → when inherited: its source, package, renaming, and the name as `inherited`;
                          when its version is unsaid: the offer's; purpose: its own, else the offer's
  none, and not whole   → an inherited source is Unknown, an unsaid version Unknown
  purpose: else Use

Membership::of(manifests, workspaces):
  direct[w] = the manifests w's globs take, none when w is of another family
  for each workspace w: its members = direct of every workspace reached from w through members that are
  workspaces (pathfinding's dfs_reach); each member gets w, in workspace order

replacements(m), in resolution.rs:
  none of its workspaces → its own
  D = the deepest directory of its workspaces
  → those of its workspaces in D, then those of the manifests in D, then, where one of those workspaces'
    reach is the workspace, those of every manifest that shares a workspace with m

resolve(d, m):
  Member or Linked → named(d)
  Registry or Unknown → the first replacement in force for d's package that holds decides:
     its source (by name: named), only a Local or an Address counts
     holds = (any version, or the one d needs written the same, or Unknown when not known)
             and, when it is taken only where it fits, the pack's fit of the version of the package in its
             directory
     Yes → that source;  Unknown → Unknown;  No → the next
  Local(x), called by its package's own name → called what the first package in x calls itself

named(d, m):  near = the manifests of d's package name that share a workspace with m, far = the others
  Linked: one near → together;  none near → Registry;  else Unknown
  Member: one near, or none near and one far → its directory;  else Unknown
together(q): q's version Unknown or d's not stated → Unknown;
             pack.fits(q's version, d's).and(m's linking): Yes → q's directory, No → Registry, else Unknown

alias::File::read(path):
  own, then what it extends, the last first, each followed by what it extends, none twice along one way
  base, files, include, exclude, aliases: each from the first part that says it (`first`)
  base, files, include, exclude at the file's directory; aliases from base when there is one
  references: each a File of its own, alone

alias::Files::resolve(file, text, find):
  for each FileMap: the File of the nearest directory above the file that has one, else the next FileMap
    speakers(file): itself, when it has no references or covers the file; else the references that cover it;
                    else all of them, when it has no aliases; else itself
    each speaker: the first of paths(text) where find has something; they must all be equal (itertools'
    all_equal_value), else the next FileMap
```

## 5. Kinds

- **Packs** are the main kind. A manager is a language with a pack whose module alone knows its format. Adding
  one is a language file and a pack; nothing here changes.
- **Source** has seven kinds, the contract's. Each is one arm of `resolve` and `named`; `Inherited` is turned
  into another by inheriting, or stays where no workspace offers it and all is known.
- **Parent** has three kinds, and a manifest may have none: each one arm of `above` or of Ancestry's end.
- **Workspace** comes from two kinds of file, which differ only in where they are read.
- **Alias kinds** are data: a list of names in the language file. alias::Files ask them in order.
- **alias::Path**, **Fit**, **Linking** and Members' include or exclude are closed choices.

## Decided

- The crate is `packaging`, as lang's definition names the same system: `packages` is the std layer's directory,
  and `manifest` would say it reads manifests, which the packs do.
- One word for alias files: `alias`, here and in the contract, whose interface is `aliases`, read through its
  world `aliaser` by `alias-file`; what one says is the contract's `Settings`. The crate's own are Alias,
  Aliases, alias::File, Part, alias::Path, alias::Files, the FileMaps in it, and `Pack::alias_kinds`.
- Whether a version fits, whether a replacement holds and whether a workspace links are each the contract's
  `Fit`, given `and` here: the crate had its own `Answer` of the same three cases (the design's), turned case
  for case from the pack's.
- Whether a pack reads alias files is told by what its module exports: beyond the packager's, its export must be
  the aliaser's. A module built for another contract (an old one answered `mapping`) once loaded as one that reads
  none, and its projects lost every alias without a word; it is refused now, its error saying so.
- A family's pack is that of its first language that has one; a Package's language is that language. A family's
  alias files are read once, by it.
- What a pack answers is made from the root once, as it is read, but a manifest's entries and its parent, which
  are followed where they are asked, and what it says as a workspace, which its Workspace makes from the root:
  the Manifest in `Package::manifest` keeps that part as written.
- A manifest is read again only when it names parents by their place that are here, and only with theirs: a
  parent that is the nearest workspace gives no text (the design gave it). The second reading is taken as it
  is: one that disagrees with the first on its parent is no failure (the design's `disagree`, which the code
  never had).
- The walk of parents stops at the nearest workspace: what that workspace's manifest inherits in turn is not
  followed (the design followed it; the code's answer stays).
- `**` in a glob matches any number of segments. Include and exclude match a path itself, not what is below a
  directory they match (the design had `covers`; the code's answer stays). A member glob matches the manifest's
  directory, or is the manifest's path written as it is.
- Members are those the globs take, a workspace's own manifest too when a glob takes it (the design left it
  out; the code's answer stays).
- Linking, of a manifest: none of its workspaces, or two that differ → Unknown; else what they all say. A
  Package keeps it as the contract's Linking.
- An offer is found by its name: an inherited name, else the package's own (the design found an unstated
  version by the offer's package; for Maven the two are one). An inherited name not offered where all is known
  stays `Inherited` (the design made it Unknown).
- A replacement names one version: it holds when that is the requirement written the same, not when the
  requirement is not known (the design made that Unknown). A fitting replacement's version is that of the
  package in its directory as written; by name, it is not known.
- A replacement by name, and every name, is found from the manifest being resolved, not from the file that
  wrote the replacement. Replacements of a workspace whose reach is the workspace are those of every manifest
  that shares a workspace with the one resolved.
- A path leads to a package when it is that package's directory: the first manifest of the family there.
- Exported names: the one that fixes most text before its `*` wins, then the longer name. Alias names: the one
  that fixes most wins, then the first written, as the compilers that read them do; `Aliases` rank both alike,
  and Exports put the longer first.
- What is extended or referred to is the first of the pack's candidates that is a file of the project, one in a
  package being where `Packages::locate` says; nothing else is tried (the design added the referrer's
  extension and a directory's alias file; the pack gives those candidates). A relative text is asked like any
  other (the design refused it).
- No reasons are kept for what is not known, and no kinds of failure: the contract's `Source::Unknown` and
  `Linking::Unknown` have none, and nobody reads one.
- Workspaces are found by path as a list finds (`find_by_path`): two families could read one file, so a path is
  not known to name one workspace. A package is got by path, the first there, as its users asked before.
- Paths: each part is a sub-concept of the one before it. The contract's records, Fit and Offers among them, are
  where the macro declares them, `contract.rs`, as the pack crate has its own; the manifests of a family are `manifests.rs`, beside `packages.rs` and
  `workspaces.rs`, and their type, which wraps a map by path, is ManifestMap. `contract.rs` stays, beside
  `pack.rs`, which is not all that uses it: contract is the word for a WIT agreement. `resolution.rs` is named
  for the act, `resolution::resolve`: a Source is the contract's, and `source` is the crate beside this one that
  reads a repository's code. The project's files are a Listing: a tree is what package managers print of
  dependencies, and Files are alias files. `pack.rs` stays until the word changes in every package at once.
- Alias and Aliases are in `alias/aliases.rs`, passed on by `alias.rs`, not declared there: `alias.rs` passes on
  alias::Files too, which are made of Aliases, and the two files would be a circle. Alias files ask for a path in a
  package through `locate`, and not Packages itself: a package's Exports are Aliases, so the modules `alias`,
  `packages` and `package` would be another.
- The Manifest is made whole in `contract.rs`; Ancestry, which calls its `stated`, is `inheritance.rs` (Cargo's and
  Maven's word for what it does), and Membership `membership.rs`, both at the root beside `manifests.rs`, which they
  ask.
- The contract's record of a manifest is `manifest` (it was `package`, read beside the crate's own Package). Renaming
  it changed the contract, whose version went from 0.3.0 to 0.4.0. A module built for 0.3.0 has the same shape
  and would load all the same, so a pack is refused by the version its imports name.
- Inside the crate the contract is reached as `contract::manifests` and `contract::aliases`, never as their records
  alone where the crate has a word of its own: `contract::aliases::Alias` beside the crate's Alias,
  `contract::manifests::Workspace` beside its Workspace. Those the crate gives as its own public values (Dependency,
  Source, Name, …) are used as the crate's root names them.
- `File::speakers` keeps its name (`covering` was asked): the requirements say a file is spoken for, and when
  no reference covers a file its speakers are the file itself, or all its references though none covers it.
