# Concepts: the linked code of a project

A compiler's linker for names, over many languages. What reading found comes in (`source::Code`). A `Graph` goes
out: every written name bound to where it leads, and the documents, mentions and ties that search and the page are
made of.

## 1. The concepts

**Primitive values**, `reference/` and `declaration.rs`:

- `Name` (`reference/name.rs`): a name in full as written, with where its module part ends (`module_end`). It
  answers `module()` and `cuts(language)`: the ends of `\Symfony`, `\Symfony\Process` and all of it.
- `Target` (`reference/target.rs`): where a name leads, one choice of cases: a `Declaration` (its id, the file it
  is reached in, its own or one that passes it on, and what a module passes on from outside), a `File` (and what it
  passes on), `Several` files, `External`, `Library`, `Unknown`. Asked `declaration()`, `file()`, `origins()`.
- `Origin`, `Outside` (`reference/origin.rs`): what a name is outside the project where a file only passes it on: its
  name there and where `Outside` it is from: a package, the language's library, or not known.
- `Declaration` (`declaration.rs`): a declaration of the project: what its file says of it (`syntax`, lang's
  `lang::Declaration`), its number (`DeclarationId`, lang's), its file, whether it is test code, and its `Types`
  (what it makes, its owner, each parameter's `ParamType`). Every function of this crate that passes a declaration
  passes a `DeclarationId`; a file is still a bare `u32`, its index in the graph's files.
- The parser's `Kind`, `Span`, `Path`, and `Named` (`named.rs`: an import or a reference a file writes) are taken as
  they are. A language's rules of naming are `lang`'s `Language` and its `imports()`.

**What reading found**, `file.rs`:

- `File` (entity, by path): one file as read: language, test, unparsed line, its declarations, pieces, allows,
  references.
- `Files` (value): all files, all declarations and the names each file was read with, borrowed. Asked by path
  (`get_by_path`, `beside`), by file (`root`, `declarations_of`, `declared_as`: an exported name undone) and by a
  declaration's number: `declaration`, `file_of`, `file`, `names`, `upward` (it and what it is in), `names_of` (its
  name after those around it, nothing of a file), `is_local(id, space, name, byte)`.

**The symbol table**, `symbol`, made whole before any lookup:

- `Import` (`symbol/import.rs`): an import of the parser known by the file it is written in and its place among
  that file's imports; that is what tells two apart.
- `ImportMap`: the imports that give a name at a declaration. Asked `given(id, name)`, `innermost(files, id,
  name)`, and `opening(files, id, name)`: the imports of everything around a declaration that may give a name. An
  import that gives what the imported file calls itself is named when the map is made.
- `PreludeMap`: of each package, by its directory, the imports every file of it has (`global using`).
- `NestedMap` (a declaration by its file and the names around it; `member(files, id, name)`), `QualifiedMap` (by
  whole name, where no file is a module; `QualifiedMap::name(files, id)` is a declaration's qualified name),
  `MemberMap`, `NamespaceMap`, `Overloads`, `PartialMap` (a type written in parts), `ArityMap`.
- `Table`: these nine, and `has(type, name)`: what a type has by a name in all its parts.

**Packages**, crate root:

- `Package`, `Dependency`, `Workspace`: `packaging`'s.
- `Packages` (`package.rs`): the project's packages, the one each file is in, found once when it is made by one rule
  (`holding`: its manifest's own, else the nearest of its language), and its aliases for paths. Asked `of_file`,
  `get_by_path`, `of(language)`, `dependency`, `longest(language, file, text)` (the package a name starts with),
  `aliased`.
- `Borders` (`border.rs`): of each file, the package that bounds what its code sees, and what each such package sees.
  Asked `bound(file)`, `sees(from, to)`.

**Modules**, `module`:

- `Modules`: the module each file is (`name(file)`), and by family of languages a `ModuleMap` of the files of each
  module. Asked `of(language)`, `at(language, path)`, `entry(package)`, `offered(package, name)`.
- `ModuleMap`: the files of a module by its name. Asked `get`, `longest(base, parts, least)`, `under`, `exact`.
- `Place`: where a path leads: the files of one module and the names left inside. Asked `file(own)` and
  `declared(files, nested)`.
- `name::of`, `name::described`: the module a file is, by the language's module system.

**Resolution**, `resolve`:

- `Resolver` (`resolver.rs`): the project as it is linked: `Files`, `Table`, `Modules`, `Packages`, `Borders`, all
  made before a name is looked up and never written after. It keeps nothing it finds, and has no lookup of its own.
- `Site` (`site.rs`): where a name is written: the files, the declaration's number, the language, the byte, whether
  it is meant from outside. Asked `named`, `import(import)` (where an import is written), `file`, `upward`, `module`,
  `namespace`, `near`, `start(module)`.
- `Want` (`want.rs`): what a declaration must be to be named there: a `Role` (value, type, member, member-or-value
  `Near`, path) and an arity. Asked `fits(declaration, arity, language)`, `pick(files, ids, left)`, `around()`.
  Every lookup takes a `Site` and a `Want`.
- `Scope`: a region names are bound in where files are modules: `Body`, `Ancestors`, `Imports`, `Module`,
  `Siblings`, `Globs`. `bind(resolver, parts)` → `Binding`.
- `Binding`: a scope's answer: `Declared(Id)` | `Imported(Import)` (follow it) | `Globs(imports)` | `Inherited` (ask
  the supertypes) | `Unbound` (look further) | `Unknown` (stop).
- `Resolution` (`resolution.rs`): what a name resolves to: `Declaration(Id)` | `Parts(Id, files)` (a type in parts)
  | `Reexport(file, Export)` | `Passes(Id, origins)` (a module in a file passing on what is outside) | `File` |
  `Several` | `Outside(Outside)`. `told(files, overloads)` makes an overload only its file; `target(files)` gives a
  `Reference` its `Target`. `outside(packages, site, text)` is where a name of no file here is from.
- `Qualified` (`qualified.rs`): a `Resolution` with the whole name it was found by, where no file is a module.
- `Sight` (`sight.rs`): what the code at a site sees of the project by qualified name (`is_space`, `has`, `files`),
  and the steps of the lookup where no file is a module that choose among it (`one`, `right_in`, `right_inside`,
  `resolution`, `longest`).
- `SourceMap`, `Chase` (`global.rs`): what each import of everything is of, kept while one name is looked up where no
  file is a module; and one chase through imports: those it has followed, and that map.
- `Supertypes` (`supertypes.rs`): an iterator over the types a type extends, then theirs, each once, nearest first;
  each is `Known(Id)` or `Unknown`. `member(want, language, name)`: of the first that has it, else unknown if one was.
- `Relay`, `Trail` (`locator.rs`): how a file passes on what it names by a name (the imports that give it, else its
  imports of everything that pass on), and the places and imports a chase through re-exports has passed.
  `follow(resolver, place)` (the declaration a place passes on) and `passed(resolver, place)` (what it passes on from
  outside) both ask `Relay` and follow an import by one step each (`declared`, `origins`).

**The result**, crate root:

- `Graph` (`graph.rs`): files, declarations, references, packages, languages, workspaces, ignored paths, and what is
  written for a type elsewhere. Asked `file`, `declarations_of`, `references_of`, `package`, `path`, `inside`,
  `around`, `signature(declaration)`: `pub method save(conn: &Conn, count: u32): u32`.
- `Reference` (`reference.rs`): a written name: the declaration it is in, line, `Name`, `Target`, test, imported.
- `link::signatures::of`: the `Types` of each declaration of a file, in their order: its owner (from those before
  it), what it makes, each parameter's type.

**What search and the page are made of**, `search` and `coupling.rs`:

- `Document`: the searchable text of a declaration (`DeclarationId`): its title (its name with the one around) and
  its lines; `terms()`.
- `Terms`: the words of a text, a name by its parts and whole. `Mention`: a declared name written in code with no
  reference, from a `DeclarationId`. `search::read`: the files' text, read for these.
- `Tie`, `Ties`: how often one file names another, sure and unsure. `Ties::clusters`.

## 2. How the smaller make the larger

```
Graph ─ File, Declaration (Types), Reference ─ Name, Target, Origin (Outside);  Package, Workspace
  made by link ─ Resolver ─┬─ Files
                           ├─ Table ─ Import, ImportMap, PreludeMap, NestedMap, QualifiedMap, MemberMap,
                           │          NamespaceMap, Overloads, PartialMap, ArityMap
                           ├─ Modules ─ ModuleMap ─ Place
                           └─ Packages, Borders
           lookups ─ Site + Want, Scope → Binding → Resolution;  Qualified, Sight, Chase;  Supertypes;  Relay, Trail
search ─ Document ─ Terms, Mention;  coupling ─ Tie, Ties
```

## 3. The order

| Layer | Files                                                                  | Uses        |
|-------|------------------------------------------------------------------------|-------------|
| 0     | `reference/*` (but `reference.rs`'s `Reference`, which uses only them), `declaration`, `file` | nothing |
| 1     | `symbol/*` (the maps, `Import`, `Table`)                               | 0           |
| 1     | `package`, `border`                                                    | 0           |
| 2     | `module/*`                                                             | 0–1         |
| 3     | `resolve/resolution`, `qualified`, `binding`, `site`, `want`, `resolver` | 0–2       |
| 4     | `resolve/scope`, `sight`, `supertypes`, `locator`                      | 0–3         |
| 5     | `resolve/global`, `resolve/look`                                       | 0–4         |
| 6     | `link`, `link/signatures`, `signature`, `graph`                        | 0–5         |
| 7     | `search/*`, `coupling`                                                 | 0–6         |

No file uses one that uses it. Where two seemed to need each other:

- The `Resolver` knows nothing of the lookups: they are functions of a `Site`, a `Want` and the `Resolver`, and the
  order in which it is made (packages, modules, then the `ImportMap` with the imports that name themselves located,
  then the `Table`) is `link::resolver`'s, for locating a path is a lookup.
- Inheritance and binding: a type's supertypes are found by looking up the names it extends, and a name inside a type
  needs its supertypes. `Supertypes` is below both lookups and is given how a type name is found (`Look`, a function
  of a `Site`, a `Want` and a `Path`): the path-based lookup gives the whole lookup, the global lookup its own, with
  the `SourceMap` of the name it is looking up. Without it the two lookups and the walk would be one knot of files.
- Re-exports: `Place` says what its files declare; following what they pass on is the `Trail`'s.
- A declaration and its members: `MemberMap` and `NestedMap` answer by declaration; the members written elsewhere
  (`impl Wallet`, Go's receivers) are found from the owners in each declaration's `Types` and kept by the `Graph`.

## 4. The main flows

```
Graph::from(code)
  push each file and its declarations, numbered in path order; link::test marks the files of test modules
  link::link(files, packages, aliases), on every core:
    resolver = link::resolver: Borders, Packages (the package of each file), Modules,
               ImportMap (an import naming itself: locate its path, take the file's namespace), PreludeMap, Table
    for each file: found = find(each written name); signatures::of(found): the Types of each declaration;
                   references(found, the files it names by path, or a manifest's dependencies)
  write the references and each declaration's Types; what is written for a type elsewhere, from their owners

find(named) = look(Site::named, Want::named) → Resolution, Given → unknown, an import of everything ends `::*`,
              told(overloads), target(files)

look(site, want, path)                                 # resolve/look.rs
  where no file is a module:                           global::look
  Path:     locator::lead, else Module/Siblings, else a file by its path
  Member:   Body, and where a value fits too, Ancestors
  rooted:   locator::lead
  Near:     as a member, else as a value
  else:     local → none; chain = Imports, Module, Siblings, Globs; settle each Binding:
            Declared → it; Imported → locator::lead from the import; Globs → open_in:
            the declaration all agree on, else the one that passes something on; Inherited → Supertypes::member
            for each type around; Unknown → unknown; Unbound → next
            nothing: one part → unknown, several → locator::lead

locator::lead(site, want, path, more)                  # where a path leads
  place = near (a name in code where a declared namespace is a module: its own namespace first), else locate:
          from the root, from the roots it starts with, beside (by the module system), by alias, in a package
  none:   a package of the project by name → its manifest; else outside: a dependency (external), the library,
          unknown
  a module with nothing after it → its file; what its files declare → it (a module passes on its origins);
  a namespace in several files → Several, or unknown inside; else what its files pass on (Trail::follow, then
  Trail::passed, each asking Relay)

global::look(site, want, path)                         # where no file is a module
  a SourceMap for this one name; roots → from the module or the package root
  for each declaration around (outward): what is right in it; an import there (followed, each once on the Chase);
  its supertypes (an unknown one makes the name unknown when nothing further out has it)
  then what every file of the package names so; then elsewhere: imports of everything (one declaration among
  them), the namespaces around the file unless hidden, the whole name; nested namespaces: innermost first, and an
  import inside a namespace must agree with what is around it
  nothing found: the files that declare that name or are in that namespace (Sight::files)

Supertypes::of(type).member(want, language, name)
  each part of the type, each name it extends in order, looked up from outside it: not a type → Unknown; an
  interface a class implements where only the first is a class → skipped; else Known, then its own, once each
```

## 5. Kinds of one thing

The module system is `lang`'s `Here`: `Module` (a file is a module: Rust, Python, JavaScript), `Directory` (Go),
`Namespace` (a declared namespace: Kotlin, Java, PHP), `Nothing` (no file is a module: C#, Scala). It is asked
where it differs: `module::name::of`, `ModuleMap::under`, `Site::start`, `locator::near`, `locate` and `lead`,
`Scope`'s siblings, `QualifiedMap::new`, and `look`, which hands `Nothing` to `global::look`. A new language of an
existing system is data in its definition.

`Scope` kinds share `bind`; `Binding`, `Resolution`, `Target`, `Outside`, `Relay` and `Supertype` are closed sums: one
more case changes only those that branch on it.

## Decided

- A local or parameter in effect, or a member the type around does not declare in that file, is no reference.
- A reference in a function to what that function declares is unknown. Overloads and several declarations in one
  file give that file; the declaration only where one file is.
- Numbers follow files in path order, then the order written. All is made anew each time; nothing is written.

Where the code is not as the first design was, and why:

- Unknown has no reason (`Why`): `Target::Unknown` is one case, as other crates read it. A cycle of re-exports ends
  through the `Trail`; a cycle through imports of everything through the `SourceMap` of the name being looked up,
  which keeps the path as written while it is being followed; a cycle of inheritance has no guard of its own beyond
  `Supertypes`' set of types seen.
- Where no file is a module, the lookup is a function of the namespace system, not a chain of `Scope`s. Three of its
  behaviours are no one scope's answer, and stay so: an unknown supertype does not stop the search outward but makes
  the name unknown at its end (a scope that answered `Unknown` would stop it, one that answered `Unbound` would lose
  it: it would take a scope answer of "unknown unless something further out has it"); a field named as its type
  (`either`) looks the first part up again as a type, from the same place, once something is found; an import inside
  a namespace (`nested`) must agree with what the namespaces around have, so the answer of one scope is checked
  against those of others. Each would be one more case of `Binding` that only this lookup gives, and the chain the
  same function as now in other words.
- The caches of the lookups are not the `Resolver`'s. What imports of everything give a name was kept by file though
  no lookup was slower than about half a second without it on the largest of fifteen projects: it is not kept. What
  an import of everything is of is kept by the lookup where no file is a module for the one name it looks up, by the
  file that asks, for it is that lookup's guard against a cycle too.
- The trail through re-exports asks once how a file passes a name on (`Relay`), but `follow` and `passed` stay two
  walks: `follow` starts at the file and needs all that answer to agree, `passed` starts at the innermost module
  written in the file and takes all that give the name, or the one import of everything that passes something on.
  One walk would answer differently where these differ.
- The package entry and what a package offers are asked of `Modules`, which answer them with its map.
- The package a file is in is its manifest's own, else the nearest of its language; of two as near, the first, as
  the lookups had it (the graph's own answer took the last).
- Clusters are Leiden over the sure ties, each pair weighed by the square root of its count, with a seed: the
  requirements leave the method open, and this is today's answer.
- What every file of a package imports is kept by the directory of the package each file is in.
- `sight.rs` is beside `global.rs` in `resolve/`, not under it: the layout of a crate holds one directory below
  `src`, and no deeper.
- A file is a bare `u32`, its index in the graph's files, in this crate and in those that read the `Graph`.
