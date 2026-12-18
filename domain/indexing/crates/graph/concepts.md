# Concepts: the linked code of a project

A compiler's linker for names, over many languages. What reading found comes in. A `Project` goes out: every
written name bound to what it means, and the texts, mentions and links that search and the page are made of.

## 1. The concepts

**Primitive values**, in module `name`:

- `Path`: a place under the root. It answers for its own parts: parent, stem, extension, `is_under(dir)`.
- `Span`: bytes of one file, with the line they start on. `Lines` is a range of lines. `contains(byte)`.
- `Name`: a name as written, in parts, perhaps from the root. It answers for its parts: `head`, `rest`,
  `prefixes`, `with_head(name)` (an alias undone), and `cuts`: the spans of `\Symfony`, `\Symfony\Process` and
  all of it.
- `Role`: what the place a name is written in wants: value, type, member, value-or-type, import path. It answers
  `fits(kind, language)`: where a type is wanted, a type, an alias, or a module where the language has no classes.
- `Kind`: what a declaration is: file, module, namespace, type (class, struct, enum, interface, trait), impl,
  function, method, field, enum member, variable, alias. Asked `is_type`, `is_function`, `has_body`.
- `Id`: the number of a declaration or a piece across the project.
- `Terms`: the words of a text. `Terms.of("save_wallet")` is `save_wallet save wallet`; a question is cut alike.

**The languages**, module `language`:

- `Language`: one language and its rules of naming. It alone answers how a name is spelled and where it may
  reach. Holds: separator, member mark, roots, index names, endings, describing endings (`.d.ts`), library roots,
  `Family`, `ModuleSystem` (§5), and whether it inherits, nests namespaces, writes types in parts, tells by arity.
  Asked: `module_name(path)`, `is_library(name)` (by whole parts: `std::fs` yes, `stdx` no), `cuts(text)`.
- `Family`: languages that share paths and aliases (JavaScript and TypeScript).

**What reading found**, module `source`. All given; nothing here is computed but by asking what is held.

- `File` (entity, by `Path`): one file as it was read. It answers for what is written in it. Holds language or
  none, test, unparsed line, and its lists: `Declarations`, pieces, references, imports, locals, renames, named
  paths, test modules, namespaces. Asked: `innermost(byte)`, `is_local(name, byte)`, `imports_at(declaration)`,
  `declares_in(type, name)`, `test_at(byte)`.
- `Declaration` (entity, by `Id`): one named thing written in a file. Holds kind, name, lines, the declaration it
  is written in, exported, test, parameters, returns, receiver, supertypes and attributes as written. Asked:
  `outward()`, `path()` (`App.Db.Part`), `in_function()`, `arity()`.
- `Parameter` (value): a name, its type as written, the span of the whole type.
- `Piece` (entity, by `Id`): a part of code (call, branch, arm, loop, comment, literal) with what it lets off.
- `Reference` (entity): a name written in code. Holds the declaration it is in, line, byte, `Name`, the member
  an import picks, `Role`, glob, test, meant from outside, given, arity. It knows nothing of where it leads.
- `Import` (value): what a file brings in at a place. Holds `Name`, the declaration it is written in, what it gives
  (`Named(name)`, `Default`, `All(except)`), passed on, package-wide. Asked `binds(head)`.
- `Local` (value): a name in effect over a `Span`. `Rename` (value): a name exported under another.
- `Files` (by `Path`): `get_by_path`, `find_in(dir)`. `Declarations` (by `Id`): `get_by_id`, `find_by_name`,
  `find_in(file)`, and `target()`: one declaration is itself; several in one file are that file (overloads);
  parts of one type are its files; several in several files are those files.

**Packages**, module `package`:

- `Package` (entity, by manifest `Path`): the code under one manifest. It answers for its bounds. Holds language,
  name in code, source roots, program directories, offers by name, dependencies, references to other packages,
  workspaces. Asked: `holds(path)`, `entry()` (what it offers by no name, else first source root, else
  manifest), `offer(name)` (one that lists all it offers has nothing else), `dependency(name)`.
- `Dependency` (value): name in code, package name, from (a directory or a registry), purpose, line. Asked
  `counts()` (no development, no indirect), `directory()`.
- `Workspace` (value): packages that share one root and may link each other.
- `Aliases` (map, by `Family`): path prefix → project paths.
- `Packages` (index): `get_by_path`, `of(path)` (the manifest's own, else the deepest of its family that holds
  it), `find_by_name(name, from)` (longest name among those `from` reaches: its own, and beside it in a linking
  workspace), `visible_from(package)` (the closure of its references; manifests of one directory share it).

**Modules**, module `module`:

- `Module` (entity, by its `Name` in a language): a unit that holds declarations under one name: a file, a
  directory, or a declared namespace. It may be several files. Holds name, files, own file. Asked
  `declared(name)` → `Declarations`, `exports()`.
- `Exports` (map, of a module): what a module gives under each name. `get(name)` → `Declared(Declarations)` |
  `Passed(Import)`; renames are undone when built.
- `Modules` (index): `get(name)`, `longest(name)` → module and the rest of the name, `of(file)`.

**Scopes and answers**, module `scope`:

- `Scope` (value, kinds in §5): a region in which names are bound. It answers only from what it holds.
  `bind(head, role)` → `Binding`.
- `Binding`: `Declared(Declarations)` (one of these) | `Imported(Import)` (from outside the scope: follow it) |
  `Inherited(type)` (in its ancestors) | `Unbound` (not here, look further) | `Unknown(Why)` (stop).
- `Why`: `InFunction`, `Given`, `Builtin`, `Ambiguous`, `UnknownAncestor`, `Circular`, `Nowhere`.
- `Target`: where a reference leads. `Declaration(id)` | `File(path)` | `Files(paths)` | `Reexport(path,
  outside)` (a project file passing on what is outside) | `External(dependency, name)` | `Library(root)` |
  `Unknown(Why)`. A target with a declaration always has one file.
- `ModuleSystem` (kinds in §5): what a module is in a language. Asked `modules_of(file)` and `chain(file,
  reference)`: the scopes to ask, innermost first.

**The process**, module `resolve`: `resolve(reference)`, `lead(name, file)`, `follow(import)`,
`supertypes(type)`. `Hierarchy` is its memory: type → `Known(types)` | `InProgress` | `Unknown(Why)`.

**The result**, module `project`:

- `Owners` (relation): which type of the project owns which declaration. Asked `owner(d)`, `members(t)`, those
  written elsewhere too (`impl Wallet`, Go's receivers).
- `Project` (entity): files by path, declarations and pieces numbered, packages, workspaces, languages, ignored
  paths, and a `Target` per reference. Asked: `file(path)`, `declarations(file)`, `references(file)`,
  `package(file)`, `path(d)`, `outward(d)`, `members(d)`, `owner(d)`, `parameter_type(p)` (the declaration it
  wholly is, or outside, or neither).

**What search and the page are made of**, modules `text` and `coupling`:

- `Signature` (value): one line of a declaration: `pub method save(conn: &Conn, count: u32): u32`.
- `Document` (value): the searchable text of one declaration. Holds the declaration, its title (its name with the
  one around), its text, its `Terms` (the title's three times, then the text's).
- `Mention` (value): a declared name written in code without a reference. Holds the innermost declaration, the
  name, called.
- `Link` (value): how often code in one file names what is in another, sure and unsure. `Links` (by pair).
- `Cluster` (value): files tied by sure links. `cluster(links)` is a process.

## 2. How the smaller make the larger

```
Project
├── Files ─ File ─┬─ Declarations ─ Declaration ─ Parameter, Kind, Name, Lines
│   (Path)        ├─ Pieces ─ Piece
│                 ├─ References ─ Reference ─ Name, Role, Span     ──► Target
│                 └─ Imports, Locals, Renames ─ Name, Span
├── Packages ─ Package ─ Dependency, Workspace;  Aliases
├── Modules ─ Module ─ Files, Exports ─ Declarations | Import
├── Owners ─ Declaration → Declaration
└── made of it: Signature, Document ─ Terms, Mention, Links ─ Link, Cluster
```

## 3. The order

| Layer | Module    | Concepts                                                   | Uses                     |
|-------|-----------|------------------------------------------------------------|--------------------------|
| 0     | `name`    | Path, Span, Lines, Name, Role, Kind, Id, Terms             | nothing                  |
| 1     | `language`| Language, Family                                           | 0                        |
| 2     | `source`  | File, Declaration, Parameter, Piece, Reference, Import, Local, Rename, Files, Declarations | 0–1 |
| 2     | `package` | Package, Dependency, Workspace, Aliases, Packages          | 0–1                      |
| 3     | `module`  | Module, Exports, Modules                                   | 0–2                      |
| 4     | `scope`   | Scope, Binding, Why, Target, ModuleSystem                  | 0–3                      |
| 5     | `resolve` | resolve, lead, follow, supertypes; Hierarchy               | 0–4                      |
| 6     | `project` | Owners, Project                                            | 0–5                      |
| 7     | `text`, `coupling` | Signature, Document; Mention, Link, Cluster       | 0–6                      |

Each layer is a module of its own; `source` and `package` stand side by side and do not know each other, nor do
`text` and `coupling`. Where two seemed to need each other, a third decides:

- Inheritance and binding: a type's ancestors are found by binding its supertype names, and binding inside a type
  needs its ancestors. A `Scope` never binds through ancestors itself: it answers `Inherited(type)`, and the
  process opens it with `supertypes`. `Hierarchy` is a map the process fills; it knows no one.
- Re-exports and paths: `Exports` answers `Passed(import)`, and the process follows it. Exports knows no process.
- A declaration and its members: a declaration knows only the one it is written in. Members are the inverse of
  `Owners`, which is built from targets, above both.
- A reference and its target: `Reference` is what was written; `Target` is the project's answer, kept beside it.
- Packages and modules: modules are rooted at packages' source roots; packages know nothing of modules.

Two fixpoints, both ending because each step marks one of finitely many things for good: `supertypes(t)` marks
`t` `InProgress` before binding its supertypes, and finding it so again is `Unknown(Circular)`; `follow` keeps the
imports it is following, and meeting one again is `Unknown(Circular)`. `visible_from` is a closure over finitely
many packages.

## 4. The main flows

```
link(given) -> Project
  files = Files(given.files); packages = Packages(given.packages)
  modules = Modules(each file: its language's system.modules_of(file))
  number declarations and pieces: files in path order, then as written
  for each file f, for each reference r of f:  target[r] = resolve(r)    # or no reference
  owners = Owners(each declaration: own(d))
  return Project(files, packages, modules, target, owners)

resolve(r in f)
  if f.is_local(r.name.head, r.byte):                    no reference
  if r.given:                                            Unknown(Given)
  name = f.imports_at(r.declaration).undo_alias(r.name)  # f::read is std::fs::read
  for scope in f.language.system.chain(f, r):
    match scope.bind(name.head, r.role)
      Unbound:          continue
      Unknown(why):     return Unknown(why)
      Declared(ds):     return within(ds.target(), name.rest)
      Imported(i):      return within(follow(i), name.rest)
      Inherited(t):     for a in supertypes(t): bind in Body(a); an unknown ancestor: Unknown(UnknownAncestor)
  if r.role is member and the type around does not declare it in f:  no reference
  if name has several parts:                             return lead(name, f)
  return Unknown(Builtin)                                # len

lead(name, f)                                            # where a path leads
  roots = name.from_root ? [packages.of(f).source_root] : f.language.roots(f)
  for root in roots: if modules.longest(root + name) is (m, rest): return inside(m, rest)
  for prefix in aliases[f.family].matching(name):        return lead(prefix.replaced(name), f)
  match packages.find_by_name(name, packages.of(f))
    two:  Unknown(Ambiguous)
    one p: return inside_package(p, rest)                # offer(name), else its modules, else File(manifest)
  d = nearest manifest outward with dependency(name.head) that counts
  if d: return d.directory() ? inside_package(packages.get_by_path(d.directory()), rest) : External(d, name)
  if f.language.is_library(name):                        return Library(name.head)
  return Unknown(Nowhere)

inside(m, rest)
  if rest empty: return m.files is one ? File(m.own_file) : Files(m.files, own file first)
  match m.exports().get(longest of rest)
    Declared(ds): return within(ds.target(), what is left)
    Passed(i):    return follow(i)                       # each place once
    none:         a package of the project holds m ? File(its manifest) : Unknown(Nowhere)

follow(i)                                                # memoized, with Circular
  t = lead(i.name, i.file); return i.gives is Named(n) ? within(t, n) : t

supertypes(t)                                            # Hierarchy: InProgress, then Known or Unknown
  for s in t.supertypes as written: bind s from outside t, as resolve does
  where the language takes only the first class among interfaces, keep it so

own(d)
  impl:                     target of the type it names
  written in a type:        that type
  written in an impl:       own(the impl)
  field set in a method:    own(the method)
  with a receiver written:  target of the receiver
  else:                     none

documents(project)
  for d not test, not field, enum member or variable, not in a function:
    text = source lines of d, with attributes and comments above, less test lines and lines of members with
           their own document
    Document(d, title = d.name with the one around, Terms(title) x3 + Terms(text))

coupling(project)
  for r not test, from a file with a language to a file with a language:
    Declaration(id) → sure link to the declaring file;  File(p) → unsure;  any other target → none
  cluster: the k-th sure reference of a pair weighs 1/k; Louvain over files in path order, ties to the
  smaller path, moving a file only where modularity rises; keep clusters of two files or more, largest first
```

The namespace system's chain, where no file is a module: from the innermost declaration out (from outside it
when the reference is meant so): `Body(d)`, `Imports(d)`, `Ancestors(d)` where the language inherits; then
`Imports(package-wide)`; `Globs(file)` (one declaration among them, else go on); `Namespace(n)` for each namespace
around the file outward, unless a glob from outside the project hides it; `Root(visible_from(package))`.

## 5. Kinds of one thing

`ModuleSystem`. All share `chain` for files of a path-based language, written once: for a member of the type around,
`Body(type, this file only)`, and where it may be a value too, `Ancestors(type)`; then `Imports(nearest)`, `Module(enclosing, this file, no type's
members)`, `Siblings(module)` (the other files of the module; not the nameless namespace), `Globs(file)` (all that
lead to a declaration agree, else `Ambiguous`; if none does, the only one passing on from outside). They differ in
`modules_of(file)`:

- `Files` (Rust, Python, JavaScript): a file's path less its ending; an index name is its directory; a describing
  file is its module where nothing else is.
- `Directories` (Go): the directory.
- `Declared` (Kotlin, Java, PHP): the namespace the file says it is in, wherever it is.
- `Namespaces` (C#, Scala): no file is a module. A declaration's name is its namespaces and those around it (not
  an `impl`'s member, nor a constructor); same kind, arity and package make one type in parts; `Policy` and
  `Policy<T>` are two; a whole name declared twice is not cut shorter. It has its own `chain` (§4).

A new system is one new kind with `modules_of`, and `chain` only if it is not path-based. A new language of an
existing system is data in `Language`, nothing else.

`Scope` kinds share `bind(head, role) -> Binding`: `Body`, `Imports`, `Ancestors` (answers `Inherited(type)`, the
place in the order where ancestors are asked), `Module`, `Siblings`, `Globs`, `Namespace`, `Root`. Each holds only what it binds from; a new kind is one more, and the systems that use it list it.

`Target` kinds share being where a reference leads; `Binding` kinds share being a scope's answer; `Why` says each
unknown's reason. Each is a closed sum: one more is one more case, and only those that branch on it change.

## Decided

- A local or parameter in effect, or a member the type around does not declare in that file, is no reference.
  All else gets a `Target`; `Unknown` always says why.
- A reference in a function to what is declared in that function is `Unknown(InFunction)`.
- Overloads and several declarations in one file give that file; the declaration only where one file is.
- Cycles of re-exports or inheritance are `Unknown(Circular)`.
- `Files` targets make no link; no pick among several files, parts or overloads.
- Mentions are identifiers in the source text, outside comment pieces, equal to a declared name, where no
  declaration starts by that name on that line and no reference on that line leads to one of that name; one per
  innermost declaration and name, called where any is followed by `(` or `!(`.
- Numbers follow files in path order, then the order written; clusters are deterministic as above. All is made
  anew each time from what is given, and nothing is written anywhere.
