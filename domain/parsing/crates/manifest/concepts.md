# Concepts

The manifest crate reads the files that package managers read. It says what packages there are, which ones are
worked on together, where each thing a package needs comes from, and what names the project's settings give
its own files. Only a `Reader` knows a format. Everything else here is about packages in general.

## 1. The concepts

### Values

- **Unknown**: why something is not known. It is one of:
  - `Said`: the reader said so
  - `Outside`: a parent is outside the project
  - `NoWorkspace`: there is no workspace where one is looked for
  - `Cycle`: parents lead back to a manifest already passed
  - `Partial`: a workspace does not offer everything
  - `Unoffered`: no workspace offers an inherited name
  - `NoneNamed`: no package has the name
  - `Several`: several packages have the name where one is needed
  - `NoRange`: nothing is needed where a fit is asked
  - `Managers`: workspaces disagree on linking
  - `MayHold`: a replacement may hold
- **Answer**: a yes-or-no question's answer, `Yes | No | Unknown(why)`. Whether a version fits and whether a
  manager links members are Answers. Asked: `and(other)`, which is `No` when either is `No`, else the first
  `Unknown`, else `Yes`.
- **Path**: a place in the project, from its root, with `.` and `..` followed. A leading `..` is kept.
  *Answers for:* normal form. Asked: `join(text)` (from this directory), `directory`, `name`, `extension`,
  `with_extension(ext)` (the extension added after the name), `is_below(dir)`, `after(dir)`.
- **Glob**: a pattern over paths. `*` matches within one segment and `**` matches any number of segments.
  *Answers for:* matching. Made by `parse(text)`, which refuses what is no glob. Asked: `matches(path)`, and
  `covers(path)`, which is true when the path or a directory above it matches.
- **Place**: a path an alias file writes, as written. It is `Writer(dir, text) | Asker(text)` (`${configDir}`,
  the text after it). Asked: `at(asker)`, the Path from the writer's directory, an Asker's from the asking
  file's; `from(base, asker)`, the same with a writer's text taken from `base` instead.
- **Pattern**: a name with at most one `*`, which stands for any text. *Answers for:* fit and rank. Asked:
  `match(text)` gives the capture, or none. `beats(other)`: an exact pattern beats any `*`; otherwise the longer
  text before `*` wins, then the longer pattern.
- **Lead\<T\>**: where a name leads, `To(list of T) | Nowhere`. **Mapping\<T\>**: a Pattern and its Lead. Asked:
  `lead(capture)`, which puts the capture where `*` was. **Mappings\<T\>**: a list of Mapping. Asked:
  `get_best(text)` gives the Mapping and capture that beat the others, the first on a tie, or none.
- **Name**: what a manager calls a package. **Import**: what code calls it. An empty Import is none.
- **Version**: a package's version, `Stated(text) | Unstated | Unknown(why)`.
- **Range**: the versions a declaration needs, `Stated(text) | Unstated | Unknown(why)`.
- **Purpose**: what a dependency is for, as the reader names it. `Use` is the default.
- **Reach**, **Line**, **Family**: passed on as the reader or the language gives them.

### From outside

- **Project**: the root and its files, sorted, with ignored ones left out. Asked: `files`, `has(path)`,
  `is_dir(path)` (a file is below it), `find_named(Pattern)` (the files whose name matches), and `text(path)`,
  which replaces bytes that are not UTF-8 and fails, naming the file, when the file cannot be read.
- **Failure**: why the reading stopped. It names a file and is one of: unreadable, not understood, no glob,
  readings that disagree.

### Dependencies

- **Source**: where a declaration says something comes from. It is one of:
  - `Registry`
  - `Project(Name)` (`workspace:^1.0`)
  - `Together` (`"^1.2.0"`: the workspace where it fits, else a registry)
  - `Directory(Path)`
  - `Address(text)`: a repository, an archive
  - `Inherited(Name)` (`serde.workspace = true`, `catalog:`)
  - `Unknown(why)`
- **Origin**: where it does come from, `Registry | Directory(Path) | Address(text) | Unknown(why)`.
- **Declaration**: a dependency as one manifest writes it. *Answers for:* what was written. Holds:
  - the package Name, the Import, whether it is renamed
  - Range, Purpose (when written), whether it is optional, Line
  - Source
- **Dependency**: a declaration once inherited, with its Origin. Holds the package Name, the Import as it lands,
  whether it is renamed, Range, Purpose, whether it is optional, Line, and Origin. Asked: `is_named` (its Import
  is not empty).
- **Replacement**: one package put in place of another. Holds:
  - the replaced Name
  - the replaced version, `Any | Exactly(text) | Unknown(why)`
  - its rule, `Fitting` (`[patch]`: only where its own version fits) or `Always` (`replace`)
  - `by`, a Source

  Asked: `applies_to(range)` → Answer: `Any` → Yes; `Exactly(v)` → Yes when the range is `Stated(v)` written
  the same, Unknown when the range is Unknown, No otherwise; `Unknown(w)` → Unknown(w).

### What one file says

- **Catalog**: what a workspace offers to inherit: offers, ordered Name → Declaration, and whether it is
  `whole`. Asked: `get_by_name(name)`, and `find_by_package(name)`, the first offer of that package.
- **MemberGlobs**: a workspace's member globs, in order, each taking in or taking out (`!`). *Answers for:*
  `takes(manifest path)`: the last glob that matches the path or its directory decides; with none matching,
  no.
- **Workspace**: packages worked on together, as one file declares them. It is a manifest that says so, or a
  workspace file. Holds:
  - file Path and Family
  - MemberGlobs, Linking (an Answer), Catalog
  - Replacements, and whether it is `joint` (each member's replacements hold for all)

  Asked: `directory`.
- **Workspaces**: every workspace, in file order. Asked: `find_deepest_above(dir, family, except)`: the
  workspaces of the family in the deepest directory at or above `dir` that has one, leaving out the file
  `except`.
- **Parent**: what a manifest names as its parent, `None | Nearest | At(Path, Name?, Version?) | Elsewhere`.
  `Nearest` is the deepest workspaces of its family above it; `Elsewhere` is outside the project.
- **Exports**: the names a package offers after its own. Holds whether it is `closed`, and Mappings\<Path\>.
  Asked: `lead(subname)` gives a Lead, or none when no such name is offered. The package itself is the empty
  subname.
- **ProgramDirectories**: the directories whose files are programs (`src/bin`). Asked: `program(file)`: the
  deepest program directory above the file, joined with the first part of the rest, up to `/` or `.`; none when
  no program directory is above it.
- **Manifest**: what one manifest says, with paths from the root. Holds:
  - Path, Family, Name, Import, Version, Parent
  - its Workspace, when it is one
  - source directories, ProgramDirectories, Exports, Reach
  - Declarations and Replacements

  Asked: `directory`, `is_workspace`.
- **Manifests**: every manifest, in file order. Asked:
  - `get(path)`
  - `find_by_name(name, family)`
  - `in_directory(dir, family)`
  - `get_at(path, family)`: the manifest at that path, else the only one of the family in that directory
  - `get_parent(at, child)`: the manifest of the child's family at the path, else the one with the child's file
    name in that directory, whose name and version agree with `at` where it says them
- **Kind**: a kind of alias file, a list of names where each stands for the next (`tsconfig.json`,
  `jsconfig.json`). Asked: `first_in(project, dir)`, the file of the first name the directory has.
- **Reference**: what an alias file points to, `Beside(Place) | Package(text)` (`@org/tsconfig/base.json`).
- **Config**: what one alias file says. Holds `extends` and `references`, lists of Reference, and, each only
  when written: `base` (a Place), `names` (Mappings\<Place\>), `files`, `include` and `exclude` (lists of
  Place). The empty Config says nothing.

### Managers

- **Reader**: one manager's format, the only thing that knows it. Made by `load(bytes)`, which gives a Reader
  or a **Refusal** (why the bytes are not a reader). Asked, each failure naming the file:
  - `manifest(path, text, texts above, nearest first)` → Manifest
  - `workspace(path, text)` → Workspace, its globs parsed
  - `fits(Version, Range)` → Answer
  - `alias(path, text)` → Config; a reader that cannot read alias files gives the empty Config

  Every path the format writes is joined to the file's directory, so what the Reader gives is from the root.
- **Manager**: what a family's package manager reads. Holds the manifest Pattern (`*.csproj`), the workspace
  file Pattern when there is one (`go.work`), its Kinds in order, and its Reader.
- **Language**: its name, Family, and Manager when it has packages. **Languages**: every language. Asked:
  `managing()`: for each family, the first language that has a Manager.

### The project read

- **Membership**: which manifests belong to which workspace. Holds the pairs, built from Workspaces and
  Manifests. Asked:
  - `workspaces_of(manifest)`, deepest first, then in file order
  - `members_of(workspace)`, in file order
  - `beside(writer)`: of a manifest, the other manifests sharing a workspace with it; of a workspace, its
    members
  - `linking(writer)`: of a manifest, what all its workspaces say, combined (see Decided); of a workspace, its
    own Linking
  - `in_force(manifest)`: the replacements that hold for it, each with the Path of the file that wrote it
- **Ancestry**: the files a manifest inherits from, nearest first. *Answers for:* inheriting. Holds the
  manifests above it, nearest first; the workspaces it may inherit from, nearest first; and its `gap`, the
  Unknown that makes it not whole, when there is one. Asked: `texts(project)`, `workspaces`, `gap`,
  `inherit(declaration)`.

### Packages

- **Package**: one manifest of one family, with where each of its dependencies comes from. Holds:
  - its Language and its Manifest
  - Dependencies
  - the workspaces it may inherit from, nearest first
  - the workspaces it is a member of
  - Linking (an Answer)
  - `nested`: the directories of the other packages of its family below its directory

  Asked:
  - `directory`
  - `holds(path)`: below a source directory (its directory when it states none), and below no nested directory
  - `speaks(language)`: same family
  - `beside(other)`: they are members of one workspace
  - `import`
  - `all_named`: every Dependency `is_named`
  - `closed`
  - `lead(subname)`
  - `program(file)`
- **Packages**: every package. Asked: `get_leading(text, family)`: the package of the family whose name is the
  longest whole-segment prefix of `text`, and the rest of the text.

### Names

- **Settings**: what holds for one alias file, after what it extends, with every path from the root. Holds:
  - its file Path
  - base, `names: Mappings<Path>`, files, include and exclude (Globs), each only when some file in the chain
    says it
  - its references, each as Settings of its own with no references

  Asked: `has_names`, `covers(path)`, `speakers(file)`, `name(text, host)`.
- **SettingsMap**: every Settings, by family, kind and directory. Asked: `nearest(family, kind, dir)`, and
  `name(family, file, text, host)`, which gives a Path or nothing. `host` is the asker's test of whether a path
  is something.

### Processes

`read` reads the project, `resolve` finds a declaration's Origin, and `SettingsMap.name` finds what a text
names.

## 2. How the smaller make the larger

```
read ─┬─ Packages ── Package ─┬─ Manifest ─┬─ Name, Import, Version, Parent ── Path, Name, Version
      │                       │            ├─ Workspace ─┬─ MemberGlobs ── Glob ── Path
      │                       │            │             ├─ Catalog ── Declaration ── Source, Range, Purpose
      │                       │            │             ├─ Replacement ── Name, Source
      │                       │            │             └─ Answer
      │                       │            ├─ Exports ── Mappings<Path> ── Mapping ── Pattern, Lead
      │                       │            ├─ ProgramDirectories ── Path
      │                       │            └─ Declaration, Replacement
      │                       ├─ Dependency ── Name, Import, Range, Purpose, Origin
      │                       ├─ Workspace, Answer
      │                       └─ Language ── Family, Manager ── Pattern, Kind, Reader
      ├─ Workspaces ── Workspace
      └─ SettingsMap ── Settings ── Path, Glob, Mappings<Path>
built from: Project, Languages
through:    Manifests, Workspaces, Membership, Ancestry, Config ── Reference, Place, Mappings<Place>
```

## 3. The order

| Layer | Concepts | Uses | Module |
|---|---|---|---|
| 0 values | Unknown, Answer · Path, Glob, Place · Pattern, Lead, Mapping, Mappings, Name, Import · Version, Range · Purpose, Reach, Line, Family | earlier in the same list | `unknown`, `path`, `name`, `version` |
| 1 from outside | Project, Failure | 0 | `project` |
| 2 dependencies | Source, Origin, Declaration, Dependency, Replacement | 0 | `dependency` |
| 3 what a file says | Catalog, MemberGlobs, Workspace, Workspaces · Parent, Exports, ProgramDirectories, Manifest, Manifests · Kind, Reference, Config | 0–2 | `workspace`, `manifest`, `alias` |
| 4 managers | Reader, Refusal, Manager, Language, Languages | 0–3 | `language` |
| 5 the project read | Membership, Ancestry | 0–4 | `membership`, `ancestry` |
| 6 packages | Package, Packages, `resolve` | 0–5 | `package` |
| 7 names | Settings, SettingsMap | 0–6 | `names` |
| 8 the whole | `read` | 0–7 | crate root |

What each needs:

- Answer: Unknown. Glob, Place: Path. Mapping: Pattern, Lead. Mappings: Mapping. Version, Range: Unknown.
- Project: Path, Pattern, Failure. Failure: Path.
- Source, Origin: Name, Path, Unknown. Declaration: Name, Import, Range, Purpose, Line, Source. Dependency:
  Name, Import, Range, Purpose, Line, Origin. Replacement: Name, Source, Range, Answer.
- Catalog: Name, Declaration. MemberGlobs: Glob, Path. Workspace: Path, Family, MemberGlobs, Answer, Catalog,
  Replacement. Workspaces: Workspace. Parent: Path, Name, Version. Exports: Mappings, Lead. ProgramDirectories:
  Path. Manifest: Parent, Workspace, Exports, ProgramDirectories, Declaration, Replacement, Reach. Manifests:
  Manifest. Kind: Project, Path. Reference: Place. Config: Reference, Place, Mappings.
- Reader: Path, Manifest, Workspace, Config, Version, Range, Answer, Glob, Failure, Refusal. Manager: Pattern,
  Kind, Reader. Language, Languages: Family, Manager.
- Membership: Workspaces, Manifests, Replacement, Answer. Ancestry: Manifests, Workspaces, Project,
  Declaration, Unknown.
- Package: Language, Manifest, Dependency, Workspace, Answer. Packages: Package. `resolve`: Membership,
  Manifests, Reader, Source, Origin, Replacement.
- Settings: Reader, Config, Kind, Project, Packages, Glob, Mappings. SettingsMap: Settings, Languages.
- `read`: everything below it.

Every concept uses only its own layer, earlier in the row, or a lower layer. The module order is
`unknown, path, name, version < project < dependency < workspace < manifest < alias < language < membership <
ancestry < package < names < read`, a straight line, so there is no circle between modules either. Seven
circles were tempting. Each was broken by deciding one thing or adding one thing:

1. *A workspace's members are manifests, and a manifest may be a workspace.* Workspace knows nothing of
   manifests: MemberGlobs takes a path. **Membership** is a third concept above both.
2. *Reading a manifest needs its ancestry, and the ancestry needs the manifests read.* Each manifest is read
   twice. The first reading, from its own text alone, decides its parent and whether it is a workspace; a parent
   cannot be inherited (Maven's `<parent>` and `<modules>` are literal). The ancestry is walked over the first
   readings, for the texts; the second reading, with those texts, gives the rest. If the second reading
   disagrees on parent or workspace-ness, that is a Failure. The ancestry is walked again over the second
   readings, for the catalogs; it is the same walk, because what it follows did not change.
3. *Offers are declarations, and inheriting asks the offers.* Inheriting is a question for **Ancestry**, not for
   Declaration.
4. *Resolving a package's sources needs the other packages.* `resolve` asks Manifests and Membership, which sit
   below Package. A Package is built from what they answer.
5. *A replacement's source is resolved, and resolving consults replacements.* A replacement's source is located
   without replacing (`locate`, below). Only directories and addresses count, and they never consult
   replacements.
6. *An alias file extends files inside packages.* Settings asks Packages. Packages never ask Settings.
7. *A Kind finds its file in a directory, and the Project is from outside.* Project sits below everything a
   file says; it knows only paths and names.

## 4. Main flows

```
read(project, languages):
  managing   = languages.managing()
  first      = for language in managing, f in project.find_named(language.manager.manifest):
                 language.manager.reader.manifest(f, project.text(f), [])
  files      = for language in managing, f in project.find_named(language.manager.workspace):
                 language.manager.reader.workspace(f, project.text(f))
  early      = Manifests(first);  early_ws = Workspaces(the workspaces of first, then files)
  second     = for m in first:
                 texts = Ancestry.of(m, early, early_ws).texts(project)
                 texts empty → m
                 else n = reader of m.family .manifest(m.path, project.text(m.path), texts)
                      n.parent ≠ m.parent or n.is_workspace ≠ m.is_workspace → Failure(m.path, disagree)
                      → n
  manifests  = Manifests(second);  workspaces = Workspaces(the workspaces of second, then files)
  membership = Membership.of(workspaces, manifests)
  packages   = Packages(for m in manifests:
                 Package.of(m, Ancestry.of(m, manifests, workspaces), membership, manifests,
                            the language of m.family in managing))
  settings   = SettingsMap.of(project, managing, packages)
  → packages, workspaces, settings   (or the first Failure)

Ancestry.of(m, manifests, workspaces):          -- a walk; it ends because each file is taken once
  seen = {m.path};  if m.is_workspace: add m.workspace;  step(m.parent, m)
  step(parent, from):
    None      → end
    Elsewhere → gap Outside
    At(p)     → q = manifests.get_parent(p, from)
                none → gap Outside;  q.path in seen → gap Cycle
                else seen += q.path; add q above; if q.is_workspace: add q.workspace; step(q.parent, q)
    Nearest   → found = workspaces.find_deepest_above(from.directory, from.family, from.path)
                found empty → gap NoWorkspace
                for w in found, in file order, not in seen:
                  seen += w.path; add w
                  q = manifests.get(w.path); q is a manifest → add q above; step(q.parent, q)
  gap = the first one met; with none met, Partial when a workspace added has a catalog not whole

Membership.of(workspaces, manifests):           -- a fixpoint: it only adds, and the pairs are finite
  pairs = { (w, m) | m.family = w.family, m.path ≠ w.path, w.members.takes(m.path) }
  repeat: for (w, v) in pairs where v is a workspace: add (w, m) for every (v, m) in pairs
  until nothing is added

Membership.in_force(m):
  ws = workspaces_of(m);  ws empty → m's own replacements, each written by m
  D  = ws[0].directory
  → the replacements of each w in ws in directory D, written by w
    then those of each manifest in manifests.in_directory(D, m.family), written by it
    then, for each joint w in ws in D, those of each member in members_of(w), written by that member

Ancestry.inherit(d):
  named = none;  by_package = none
  if d.source is Inherited(n):
    named = the first get_by_name(n) along workspaces
    found → d takes named's source, package, renamed and range; keeps its own import
    none  → d.source = Unknown(gap, else Unoffered)
  if d.range is Unstated:
    by_package = the first find_by_package(d.package) along workspaces
    found → d.range = by_package.range;  none and a gap → d.range = Unknown(gap)
  d.purpose = d.purpose, else named's, else by_package's, else Use
  → d

resolve(d, m, membership, manifests, reader):
  o = locate(d.source, d.range, m.path)
  o is Registry or Unknown → o = replace(o, d, m)
  → o

locate(source, range, writer):
  Registry, Directory(x), Address(a), Unknown(w) → the same Origin
  Inherited(_) → never met: inheriting has turned it into another source
  Project(n)   → b = membership.beside(writer) named n
                 b has one → Directory(its directory)
                 else f = manifests.find_by_name(n, family): one → Directory(its directory);
                      none → Unknown(NoneNamed);  several → Unknown(Several)
  Together     → q = membership.beside(writer) named the declaration's package
                 none → Registry;  several → Unknown(Several)
                 range Unstated → Unknown(NoRange);  range Unknown(w) → Unknown(w)
                 q.version Unknown(w) → Unknown(w)
                 a = reader.fits(q.version, range).and(membership.linking(writer))
                 Yes → Directory(q.directory);  No → Registry;  Unknown(w) → Unknown(w)

replace(o, d, m):
  for (r, writer) in membership.in_force(m) where r.replaced = d.package:
    to = locate(r.by, Unstated, writer);  to is not Directory or Address → next
    h  = r.applies_to(d.range)
    if r.rule is Fitting:
      v = to is Directory(x) and manifests.get_at(x, m.family) → its version;  else Unknown(MayHold)
      f = d.range Unstated → Unknown(MayHold);  v Unknown(w) → Unknown(w);  else reader.fits(v, d.range)
      h = h.and(f)
    h Yes → return to;  h Unknown → return Unknown(MayHold);  h No → next
  return o

Package.of(m, ancestry, membership, manifests, language):
  for d in m.declarations:
    d = ancestry.inherit(d);  o = resolve(d, m, membership, manifests, language.manager.reader)
    import = d.import
    o is Directory(x), q = manifests.get_at(x, m.family), not d.renamed, d.import and q.import not empty
      → import = q.import
    add Dependency(d, import, o)
  workspaces = membership.workspaces_of(m);  linking = membership.linking(m.path)
  inheritable = ancestry.workspaces
  nested = the directories of the manifests of m.family strictly below m.directory

SettingsMap.of(project, managing, packages):
  for language in managing, kind in language.manager.kinds,
      each directory with a file named in kind: f = kind.first_in(project, that directory)
    add Settings.of(f, kind, language)

Settings.of(file, kind, language):              -- a walk; it ends because each file is taken once
  chain(f, seen) = [reader.alias(f, project.text(f))]
                   + for e in reverse(that config's extends):
                       g = find(e, f);  g found and not in seen → chain(g, seen + g)
  configs   = chain(file, {file})
  base, files, include, exclude = each from the first config that says it, each Place .at(file)
                                  (include and exclude parsed as Globs; one that is no glob → Failure(file))
  names     = whole from the first config that has them; each target Place .from(base, file) when there is a
              base, else .at(file)
  references = for e in the own config's references: g = find(e, file); found → Settings.of(g) with no references

find(reference, referrer):
  Beside(x)  → p = x.at(the file whose settings these are)
  Package(t) → (pkg, rest) = packages.get_leading(t, family);  none → passed over
               rest empty → kind.first_in(project, pkg.directory);  else p = pkg.directory.join(rest)
  project.has(p) → p
  project.has(p.with_extension(referrer.extension)) → that
  project.is_dir(p) → kind.first_in(project, p)
  else passed over

Settings.covers(f) = f in files, or not (exclude covers f) and (include given ? include covers f
                                                                   : files not given and f below the file)

Settings.speakers(f) = self, when references are empty or self.covers(f)
                       else the references that cover f, when there are any
                       else all references, when not self.has_names
                       else self

Settings.name(text, host):
  (mapping, capture) = names.get_best(text)
  found → mapping.lead(capture): Nowhere → nothing;  To(ps) → the first p in ps with host(p), else nothing
  none  → base given and host(base.join(text)) → base.join(text);  else nothing

SettingsMap.name(family, file, text, host):
  text starts with "." or "/" → nothing
  for kind in the kinds of family's manager:
    s = nearest(family, kind, file.directory);  none → next kind
    answers = the Paths from s.speakers(file) each .name(text, host), dropping nothing
    answers empty, or not all equal → next kind
    return answers[0]
  nothing
```

## 5. Kinds

- **Managers** are the main kind. Each manager is a Language with a Manager whose Reader alone knows its format.
  They all share Path, Manifest, Workspace and the rules above. Adding a manager means a new Language with a
  reader module; nothing else changes.
- **Source** has seven kinds. Each is one arm of `locate`, but `Inherited`, which inheriting turns into one of
  the others. All of them share replacement, which applies to any arm that gives `Registry` or `Unknown`. A new
  kind is one variant and one arm.
- **Parent** has four kinds. Each is one arm of `step`. A new kind is one arm, and the walk does not change.
- **Workspace** comes from two kinds of file. They differ only in where they are read from: a manifest
  workspace is also a package, and a workspace file has no parent. Everything that uses a Workspace treats both
  the same.
- **Alias kinds** are data. A Kind is a list of names, and SettingsMap asks the kinds in their order. A new kind
  is one more Kind in a Manager.
- **Reference** has two kinds, `Beside` and `Package`. **Place** has two kinds, `Writer` and `Asker`.
  **Lead** has two kinds, `To` and `Nowhere`. A replaced version has three, `Any`, `Exactly` and `Unknown`.
  Each of these is a closed choice that the format fixes.
- **Unknown** reasons: adding a reason touches only the arm that meets it.

## Decided

- A family's Manager is that of its first language that has one. A Package's language is that language.
- The Reader joins every path a file writes to that file's directory; nothing else sees a path as written but
  Place, for alias files.
- Workspace-ness and the parent come from a manifest's own text. A second reading that disagrees is a Failure.
  A manifest is read again only when its ancestry has manifests above it.
- "Above" includes the manifest's own directory but not the manifest itself. Workspaces found in one directory
  are taken in file order; those already taken are passed, and when all are, the walk ends there without a gap.
  The ancestry's gap is the first one met.
- `**` in a glob matches any number of segments. `exclude` and `include` cover what lies below a directory they
  match; member globs match a manifest's path or its directory only.
- Members are only those the globs take. A workspace is not a member of itself. Only manifests are nested
  workspaces.
- A package's workspaces for linking and being beside one another are those it is a member of. Its workspaces
  for inheriting are its ancestry.
- Linking, of a manifest:
  - no workspace → `NoWorkspace`
  - Yes and No both said → `Managers`
  - else any Unknown → the first Unknown
  - else every workspace says the same → that
- Catalog offers are found under the name they are offered as. An inherited declaration keeps its own import.
  An inherited name not found with no gap is `Unoffered`. Purpose comes from the offer by name before the
  offer by package.
- By name: exactly one beside wins, then exactly one in the family. Several is `Several`.
- Replacements:
  - A replacement's source is located from the file that wrote it: what is beside a manifest, or a workspace's
    members.
  - Only the first replacement that holds or may hold decides, in the order of `in_force`.
  - A replacement's version is that of the package where it leads; with no package there, and for an address,
    it is not known, and a `Fitting` replacement may hold.
  - A Range that is not stated never matches an `Exactly`.
  - When the rule is `Fitting` and nothing is needed, the replacement may hold.
  - The members of a joint workspace are counted in member order.
- A path leads to a package when it is the package's manifest, or a directory holding the only manifest of its
  family. A landing import is taken only when that package states one. It applies to every Directory origin,
  replaced or not.
- `holds` leaves out the directories of deeper packages of the same family. Two packages of a family in one
  directory both hold its files.
- The reader marks Exports as `closed`. On a tie, the reader gives names in the order the manager prefers, so
  Foundry's last-written names come first.
- Relative texts are not names. A matched name that leads nowhere gives nothing, and the base is not tried.
  Speakers that give nothing do not vote.
- `files` and `include` together cover their union. References are not inherited. The asker of every Place in
  a chain is the file whose settings these are.
- What is extended or referred to is found in this order: the file, then the file with the referrer's
  extension, then the alias file of its kind in that directory. A package name with no rest gives the alias
  file of its kind in the package's directory.
