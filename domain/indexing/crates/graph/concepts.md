# Concepts: the linked code of a project

A compiler's linker for names, over many languages. What reading found comes in (`source::Code`). A `Graph` goes
out: every written name bound to where it leads, and the documents, mentions and links that search and the page are
made of.

## 1. The concepts

**Primitive values**, crate root and `symbol`:

- `Name` (`name.rs`): a name in full as written, with where its module part ends (`module_end`). It answers
  `module()` and `cuts(language)`: the ends of `\Symfony`, `\Symfony\Process` and all of it.
- `Id` (`symbol/id.rs`): a declaration, by its number across the project. Every function of this crate that passes a
  declaration passes an `Id`; a bare number is turned into one where it comes from the parser (`Node.parent`,
  `Import.within`, `Named.from`), and back only where the `Graph`'s nodes and references, which other crates read,
  hold numbers.
- What the parser gives is taken as it is, from `lang`: `Node` (a declaration), `Kind`, `Span`, `Path`, `Named` (a
  written name), and `Binding`, which this crate calls `Import` everywhere. A language's rules of naming are `lang`'s
  `Language` and its `imports()`: there is no language module here.

**What reading found**, `file.rs` and `symbol`:

- `File` (entity, by path): one file as read: language, test, unparsed line, its nodes, pieces, allows, references.
- `Files` (value): all files, all nodes and the names each file was read with, borrowed. Asked `get_by_path`,
  `beside(file, path)`, `node(id)`, `root(file)` (the declaration that is the file), `file_of(id)`,
  `declared_as(file, rest)` (an exported name undone), `nodes_of`, `around`, `names_of`.
- `Declaration` (value): one declaration as it is in the code, read from `Files` alone. Asked `id`, `file`, `names`,
  `upward`, `is_local(space, name, byte)`, `opening(name)` (the imports of everything around it), `around`, `name`
  (its qualified name).

**The symbol table**, `symbol`, made whole before any lookup:

- `ImportMap`: the imports that give a name at a declaration. Asked `given(id, name)`, `innermost(declaration,
  name)`. An import that gives what the imported file calls itself (Go's) is named when the map is made.
- `PreludeMap`: of each package, by its directory, the imports every file of it has (C#'s `global using`).
- `NestedMap` (a declaration by its file and the names around it; `member(declaration, name)`), `QualifiedMap` (by
  whole name, where no file is a module), `MemberMap`, `NamespaceMap`, `Overloads`, `PartialMap` (a type written in
  parts), `ArityMap`.
- `Table`: these nine, and `has(type, name)`: what a type has by a name in all its parts.

**Packages**, crate root:

- `Package`, `Dependency`, `Workspace`: `manifest`'s.
- `Packages` (`package.rs`): the project's packages and its aliases for paths. Asked `get_by_path`, `of(language)`,
  `around(language, path)`, `directory_of(file)`, `dependency`, `longest(language, file, text)` (the package a name
  starts with), `aliased`.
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

- `Resolver` (`resolver.rs`): what is known of the project, all of it made before a name is looked up (`Files`,
  `Table`, `Modules`, `Packages`, `Borders`), and two caches: what imports of everything give a name (`opened`), and
  what an import of everything is of, by its qualified name (`sources`). It has no lookup of its own.
- `Site`: where a name is written: a `Declaration`, the language, the byte, the `Role` wanted, whether it is meant from
  outside, the arity. Asked `named`, `of(import)`, `import(import)`, `upward`, `around`, `fits(node, arity)`,
  `pick(ids, left)`, `module`, `namespace`, `near`, `start(module)`.
- `Role`: value, type, member, member-or-value (`Near`), path.
- `Scope`: a region names are bound in where files are modules: `Body`, `Ancestors`, `Imports`, `Module`, `Siblings`,
  `Globs`. `bind(resolver, parts)` → `Binding`.
- `Binding`: a scope's answer: `Declared(Id)` | `Imported(Import)` (follow it) | `Globs(imports)` | `Inherited` (ask
  the supertypes) | `Unbound` (look further) | `Unknown` (stop).
- `Resolution` (`resolution.rs`): what a name resolves to: `Declaration(Id)` | `Parts(Id, files)` (a type in parts) |
  `Reexport(file, Export)` | `Passes(Id, origins)` (a module in a file passing on what is outside) | `Target`.
  `told(files, overloads)` makes an overload only its file; `split(files)` gives a `Reference` its target, declaration
  and origins.
- `Qualified` (`qualified.rs`): a `Resolution` with the whole name it was found by, where no file is a module.
- `Supertypes` (`supertypes.rs`): an iterator over the types a type extends, then theirs, each once, nearest first;
  each is `Known(Id)` or `Unknown`. `member(site, name)`: of the first that has it, else unknown if one was.
- `Trail` (`locator.rs`): the places and imports a chase through re-exports has passed. `follow(resolver, place)` (the
  declaration a place passes on) and `passed(resolver, place)` (what it passes on from outside).
- `Memo`: a cache kept by file.

**The result**, crate root:

- `Graph` (`graph.rs`): files, nodes, references, packages, languages, workspaces, ignored paths, and what is written
  for a type elsewhere. Asked `file`, `nodes_of`, `references_of`, `package`, `path`, `inside`, `around`, `line(node)`:
  `pub method save(conn: &Conn, count: u32): u32`.
- `Reference`: a written name: the declaration it is in, line, `Name`, origins, `Target`, the declaration it names
  when one is known, test, imported. `Target`: `File` | `Several` | `External` | `Library` | `Unknown`. `Origin`: what
  a name is outside, as a file only passes it on.
- `Typed` (`link/typed.rs`): what the types a file's signatures write are: the project type of each parameter and
  return, the owner of each member, the parameters whose type is outside.

**What search and the page are made of**, `search` and `coupling.rs`:

- `Document`: the searchable text of a declaration: its title (its name with the one around) and its lines; `terms()`.
- `Terms`: the words of a text, a name by its parts and whole. `Mention`: a declared name written in code with no
  reference. `search::read`: the files' text, read for these.
- `Link`, `Links`: how often one file names another, sure and unsure. `Links::clusters`.

## 2. How the smaller make the larger

```
Graph ─ File, Node, Reference ─ Name, Target, Origin;  Package, Workspace
  made by link ─ Resolver ─┬─ Files ─ Declaration ─ Id
                           ├─ Table ─ ImportMap, PreludeMap, NestedMap, QualifiedMap, MemberMap,
                           │          NamespaceMap, Overloads, PartialMap, ArityMap
                           ├─ Modules ─ ModuleMap ─ Place
                           └─ Packages, Borders
           lookups ─ Site, Scope → Binding → Resolution;  Qualified;  Supertypes;  Trail
search ─ Document ─ Terms, Mention;  coupling ─ Link, Links
```

## 3. The order

| Layer | Files                                                       | Uses        |
|-------|-------------------------------------------------------------|-------------|
| 0     | `name`, `symbol/id`, `target`, `file`                       | nothing     |
| 1     | `symbol/*` (`Declaration`, the maps, `Table`)               | 0           |
| 1     | `package`, `border`                                         | 0           |
| 2     | `module/*`                                                  | 0–1         |
| 3     | `resolve/resolution`, `qualified`, `memo`, `binding`, `site`, `resolver` | 0–2 |
| 4     | `resolve/scope`, `sight`, `supertypes`, `locator`           | 0–3         |
| 5     | `resolve/namespace`, `resolve/look`                         | 0–4         |
| 6     | `reference`, `link`, `link/typed`, `signature`, `graph`     | 0–5         |
| 7     | `search/*`, `coupling`                                      | 0–6         |

No file uses one that uses it. Where two seemed to need each other:

- The `Resolver` knows nothing of the lookups: they are functions of a `Site` and the `Resolver`, and the order in which
  it is made (packages, modules, then the `ImportMap` with the imports that name themselves located, then the
  `Table`) is `link::resolver`'s, for locating a path is a lookup.
- Inheritance and binding: a type's supertypes are found by looking up the names it extends, and a name inside a type
  needs its supertypes. `Supertypes` is below both lookups and is given how a type name is found (`Look`, a function
  of a `Site` and a `Path`): the path-based lookup gives the whole lookup, the namespace lookup its own. Without it the
  two lookups and the walk would be one knot of files.
- Re-exports: `Place` says what its files declare; following what they pass on is the `Trail`'s.
- A declaration and its members: `MemberMap` and `NestedMap` answer by declaration; the members written elsewhere
  (`impl Wallet`, Go's receivers) are found from `Typed`'s owners and kept by the `Graph`.

## 4. The main flows

```
Graph::from(code)
  push each file and its nodes, numbered in path order; link::test marks the files of test modules
  link::link(files, packages, aliases, types), on every core:
    resolver = link::resolver: Borders, Packages, Modules,
               ImportMap (an import naming itself: locate its path, take the file's namespace), PreludeMap, Table
    for each file: found = find(each written name); Typed::of(found); references(found, the files it names by path,
                   or a manifest's dependencies)
  write the references, and what Typed says into the nodes

find(named) = look(site of named) → Resolution, Given → Unknown, an import of everything ends `::*`, told(overloads)

look(site, path)                                       # resolve/look.rs
  where no file is a module:                           namespace::look
  Path:     locator::lead, else Module/Siblings, else a file by its path
  Member:   Body, and where a value fits too, Ancestors
  rooted:   locator::lead
  Near:     as a member, else as a value
  else:     local → none; chain = Imports, Module, Siblings, Globs; settle each Binding:
            Declared → it; Imported → locator::lead from the import; Globs → open_in (cached):
            the declaration all agree on, else the one that passes something on; Inherited → Supertypes::member
            for each type around; Unknown → unknown; Unbound → next
            nothing: one part → unknown, several → locator::lead

locator::lead(site, path, more)                         # where a path leads
  place = locate: from the root, from the roots it starts with, beside (by the module system), by alias, in a package
  none:   a package of the project by name → its manifest; else a dependency (external), the library, unknown
  a module with nothing after it → its file; what its files declare → it (a module passes on its origins);
  a namespace in several files → Several, or unknown inside; else what its files pass on (Trail::follow, then
  Trail::passed)

namespace::look(site, path)                            # where no file is a module
  roots → from the module or the package root
  for each declaration around (outward): what is right in it; an import there (followed, each once); its
  supertypes (an unknown one makes the name unknown when nothing further out has it)
  then what every file of the package names so; then elsewhere: imports of everything (one declaration among
  them), the namespaces around the file unless hidden, the whole name; nested namespaces: innermost first, and an
  import inside a namespace must agree with what is around it
  nothing found: the files that declare that name or are in that namespace

Supertypes::of(type).member(site, name)
  each part of the type, each name it extends in order, looked up from outside it: not a type → Unknown; an
  interface a class implements where only the first is a class → skipped; else Known, then its own, once each
```

## 5. Kinds of one thing

The module system is `lang`'s `Here`: `Module` (a file is a module: Rust, Python, JavaScript), `Directory` (Go),
`Namespace` (a declared namespace: Kotlin, Java, PHP), `Anywhere` (no file is a module: C#, Scala). It is asked
where it differs: `module::name::of`, `ModuleMap::under`, `Site::start`, `locator::locate` and `lead`, `Scope`'s
siblings, and `look`, which hands `Anywhere` to `namespace::look`. A new language of an existing system is data in
its definition.

`Scope` kinds share `bind`; `Binding`, `Resolution`, `Target` and `Supertype` are closed sums: one more case changes
only those that branch on it.

## Decided

- A local or parameter in effect, or a member the type around does not declare in that file, is no reference.
- A reference in a function to what that function declares is unknown. Overloads and several declarations in one
  file give that file; the declaration only where one file is.
- Numbers follow files in path order, then the order written. All is made anew each time; nothing is written.

Where the code is not as the first design was, and why:

- Unknown has no reason (`Why`): `Target::Unknown` is one case, as other crates read it. A cycle of re-exports ends
  through the `Trail`, a cycle through imports of everything through the `sources` cache, which keeps the path as
  written while it is being followed; a cycle of inheritance has no guard of its own beyond `Supertypes`' set of
  types seen.
- Where no file is a module, the lookup is a function of the namespace system, not a chain of `Scope`s: an unknown
  supertype does not stop the search outward but makes the name unknown at its end, and a field named as its type
  (`either`) and imports inside a namespace (`nested`) look again; none of these is one scope's answer.
- `Reference` holds a target, a declaration and origins side by side, as `Resolution::split` gives them, for the crates
  that read the `Graph` read them so; and `Origin` holds a `Target`, though only `External`, `Library` or `Unknown`
  are there.
- An import is known by where it is kept (`symbol::kept`), not by a number: every import is read once and stays
  where it was while the project is linked.
- The package entry and what a package offers are asked of `Modules`, which answer them with its map.
- Clusters are Leiden over the sure links, each pair weighed by the square root of its count, with a seed: the
  requirements leave the method open, and this is today's answer.
- What every file of a package imports is kept by the directory of the package each file is in, found once by the
  file's own language; it was found again for each name by the language of the file that asks.
