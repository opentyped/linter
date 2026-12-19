# Concepts: the linked code of a project

A compiler's linker for names, over many languages. What reading found comes in (`source::Code`). A `Graph` goes
out: every written name bound to where it leads, and the mentions, ties and text of the files that search and the
page are made of.

## 1. The concepts

**Primitive values**, `reference/` and `declaration.rs`:

- `Name` (`reference/name.rs`): a name in full as written, with where its module part ends (`module_end`). It
  answers `module()` and `cuts(language)`: the ends of `\Symfony`, `\Symfony\Process` and all of it.
- `Target` (`reference/target.rs`): where a name leads, one choice of cases: a `Declaration` (its id, the file it
  is reached in, its own or one that passes it on, and what a module passes on from outside), a `File` (and what it
  passes on), `Several` files, `External`, `Library`, `Unknown`. Asked `declaration()`, `file()`, `origins()`.
- `Origin`, `Outside` (`reference/origin.rs`, named for the type it declares): what a name is outside the project where a file only passes it on:
  its name there and where `Outside` it is from: a package, the language's library, or not known.
- `Declaration` (`declaration.rs`): a declaration of the project: what its file says of it (`syntax`, lang's
  `lang::Declaration`), its number (`DeclarationId`, lang's), its file, whether it is test code, and its `Types`.
  Every function of this crate that passes a declaration passes a `DeclarationId`, and one that passes a file a
  `FileId`.
- `Types`, `ParamType` (`declaration.rs`): what the types a declaration's signature writes were found to
  be: what it makes, its owner, each parameter's type; the `Target` of the type it is written for (an `impl`'s name, the receiver of a method written outside its type)
  and, of an `impl`, that of
  each it says it implements. Beside them `declaration::signature`, the whole signature in one
  line: `pub method save(conn: &Conn, count: u32): u32`.
- `Occurrence` (`resolve/occurrence.rs`): a name a file writes that is looked up: a `Reference` or an `Import` of
  the parser, in the order written. The parser's `Kind`, `Span` and `Name` (a path as written) are taken as they
  are. A language's rules of naming are `lang`'s `Language` and its `modules`.

**What reading found**, `file.rs` and `unit.rs`:

- `File` (entity, by path): one file as read: language, test, unparsed line, its declarations, pieces, comments,
  references. `FileId`: a file known by its place among the graph's files, which are in path order; asked `index()`.
- `Units` (value, `unit.rs`): what reading found in every file, numbered and borrowed: the files, all declarations,
  and of each file what its unit names, gives its declarations of their own (parameters, locals), exports by
  another name and is in. Asked by path (`get_by_path`,
  `beside`), by file (`root`, `declarations_of`, `declared_as`: an exported name undone, `namespace`) and by a
  declaration's number: `declaration`, `file_of`, `file`, `upward` (it and what it is in), `names_of` (its name
  after those around it, nothing of a file), `is_local(id, space, name, byte)`.

**The symbol table**, `symbol`, made whole before any lookup:

- `Import` (`symbol/import.rs`): an import of the parser known by the file it is written in and its place among
  that file's imports; that is what tells two apart. `Import::of(units, file)` gives those of a file, and
  `Import::opening(units, id, name)` the imports of everything around a declaration that may give a name.
- `ImportMap`: the imports that give a name at a declaration. Asked `given(id, name)` and `innermost(units, id,
  name)`. An import that gives what the imported file calls itself is named when the map is made.
- `PreludeMap`: of each package, by its directory, the imports every file of it has (`global using`).
- `NestedMap` (a declaration by its file and the names around it; `member(units, id, name)`), `QualifiedMap` (by
  whole name, where no file is a module; `QualifiedMap::name(units, id)` is a declaration's qualified name),
  `MemberMap`, `NamespaceMap`, `Overloads`, `PartialMap` (a type written in parts), `ArityMap`.
- `Table`: these nine, and `has(type, name)`: what a type has by a name in all its parts.

**Packages**, `resolve/borders.rs`:

- `Package`, `Packages`, `Dependency`, `Workspace`: `packaging`'s.
- `Borders` (`resolve/borders.rs`): what the code of each file may reach of the project's packages: the package each file is in, found
  once by one rule (`resolve::holding`: its manifest's own, else the nearest of its language, which the `Graph`
  asks too), the package that bounds what its code sees, and what each such one sees; and the project's aliases
  for paths. Asked `of_file`, `get_by_path`, `of(language)`, `local(language, directory)` (the package of the
  project a local dependency is), `bound(file)`, `sees(from, to)`, `dependency`,
  `longest(language, file, text)` (the package a name starts with), `outside(language, file, text)` (where a name
  of no file here is from: a dependency, the language's library, or not known), `aliased`.

**Modules**, `module`:

- `Modules`: the module each file is (`name(file)`), and by family of languages a `ModuleMap` of the files of each
  module, made once from the files and the namespaces they say, before tests are marked. Asked `of(language)`,
  `tests(said)` (the files below a module some file calls a test), and, given the `Units` to find a file by its
  path, `at(units, language, path)`, `entry(units, package)`, `exported(units, package, name)`.
- `ModuleMap`: the files of a module by its name. Asked `get`, `longest(base, parts, least)`, `under`, `exact`.
- `Place`: where a path leads: the files of one module and the names left inside. Asked `file(own)` and
  `declared(units, nested)`.
- `name::of`, `name::described`: the module a file is, by the language's module system.

**Resolution**, `resolve`:

- `Environment` (`environment.rs`): what names are looked up in: the project as it is linked, `Units`, `Table`,
  `Modules`, `Borders`, all made before a name is looked up and never written after. It keeps nothing it finds, and
  has no lookup of its own.
- `Site` (`site.rs`): where a name is written: the units, the declaration's number, the language, the byte, whether
  it is meant from outside. Made `new`, `of(occurrence)`, `import(import)` (where an import is written); asked
  `file`, `upward`, `module`, `namespace`, `near`, `start(module)`.
- `Role`, `Want` (`role.rs`): what a declaration must be to be named there: a `Role` (value, type, member, member-or-value
  `Near`, path) and an arity; `From` an `Occurrence`. Asked `fits(declaration, arity, language)`, `pick(units, ids,
  left)`, `around()`. Every lookup takes a `Site` and a `Want`.
- `Scope`: a region names are bound in where files are modules: `Body`, `Ancestors`, `Imports`, `Module`,
  `Siblings`, `Globs`. `members`, `beside` and `chain` give those a name is looked for in, an iterator, innermost
  first; `bind(env, parts)` → `Binding`.
- `Binding`: a scope's answer: `Declared(Id)` | `Imported(Import)` (follow it) | `Globs(imports)` | `Inherited` (ask
  the supertypes) | `Unbound` (look further) | `Unknown` (stop).
- `Resolution` (`resolution.rs`): what a name resolves to: `Declaration(Id)` | `Parts(Id, files)` (a type in parts)
  | `Reexport(file, Export)` | `Passes(Id, origins)` (a module in a file passing on what is outside) | `File` |
  `Several` | `Outside(Outside)`. `told(units, overloads)` makes an overload only its file; `target(units)` gives a
  `Reference` its `Target`.
- `qualified::Match` (`qualified.rs`): a `Resolution` with the whole name it was found by, where no file is a
  module.
- `qualified::View` (`qualified.rs`): what the code at a site sees of the project by qualified name (`is_space`,
  `has`, `files`), and, as its own methods, the steps of the lookup where no file is a module that choose among
  it (`one`, `right_in`, `right_inside`, `resolution`, `longest`).
- `SourceMap`, `Chase` (`global.rs`): what each import of everything is of, kept while one name is looked up where no
  file is a module; and one chase through imports: those it has followed, and that map.
- `Supertypes` (`supertypes.rs`): an iterator over the types a type extends, then theirs, each once, nearest first;
  each is `Known(Id)` or `Unknown`. `member(want, language, name)` → `Member`: `Declared(ids)` of the first that has
  it, else `Unknown` if one was not here; each lookup makes its own answer of that.
- `Relay`, `Trail` (`path.rs`, path resolution): how a file passes on what it names by a name (the imports that give it, else its
  imports of everything that pass on), and the places and imports a chase through re-exports has passed.
  `follow(env, place)` (the declaration a place passes on) and `passed(env, place)` (what it passes on from
  outside) both ask `Relay` and follow an import by one step each (`declared`, `origins`).
- `resolve::look` (`resolve.rs`): the entry of every lookup, which only chooses by the module system:
  `modular::look` (`modular.rs`) where files are modules, `global::look` where none is.

**The result**, crate root:

- `Graph` (`graph.rs`): files, declarations, references, packages, languages, workspaces, ignored paths, and what is
  written for a type elsewhere. Asked `file`, `declarations_of`, `references_of`, `package`, `path`, `inside`,
  `around`, `signature(declaration)`, which asks `declaration::signature`.
- `Reference` (`reference.rs`): a written name: the declaration it is in, line, `Name`, `Target`, test, imported.
- `linking::link` (`linking.rs`): what each name every file writes is, on every core; and in it the
  `Types` of each declaration of a file, in their order: its owner (from those before
  it), what it makes, each parameter's type, and where the names of the type it is written for and of what an `impl` implements lead.

**What search and the page are made of**, `mention.rs`, `contents.rs` and `tie.rs`:

- `Mention` (`mention.rs`, at the crate's root beside `Reference`): a declared name written in code with no
  reference, from a `DeclarationId`.
- `contents::read` (`contents.rs`, `graph::contents`): the files' text, read all at once, for the mentions and for the store's
  `Document`s, the searchable text of each declaration, which are the store's (`store/src/document.rs`).
- `Tie`, `Ties` (`tie.rs`): how often one file names another, sure and unsure. `Ties::clusters`.

## 2. How the smaller make the larger

```
Graph ─ File, Declaration (Types), Reference ─ Name, Target, Origin (Outside);  Package, Workspace
  made by linking ─ Environment ─┬─ Units ─ File, Declaration
                                 ├─ Table ─ Import, ImportMap, PreludeMap, NestedMap, QualifiedMap, MemberMap,
                                 │          NamespaceMap, Overloads, PartialMap, ArityMap
                                 ├─ Modules ─ ModuleMap ─ Place
                                 └─ Borders
           lookups ─ Occurrence → Site + Want;  look → modular (Scope → Binding → Resolution) | global
                     (qualified::View → qualified::Match, Chase);  Supertypes;  Relay, Trail
Mention;  text;  tie ─ Tie, Ties
```

## 3. The order

| Layer | Files                                                                  | Uses        |
|-------|------------------------------------------------------------------------|-------------|
| 0     | `reference/*` (and `reference.rs`, which uses only them), `declaration`, `file`, `unit`, `resolve/occurrence` | nothing |
| 1     | `symbol/*` (the maps, `Import`, `Table`)                               | 0           |
| 1     | `resolve/borders`                                                      | 0           |
| 2     | `module/*`                                                             | 0–1         |
| 3     | `resolve/resolution`, `binding`, `site`, `role`, `environment`         | 0–2         |
| 4     | `resolve/qualified`, `scope`, `supertypes`, `path`                     | 0–3         |
| 5     | `resolve/global`, `resolve/modular`, then `resolve.rs`'s `look`        | 0–4         |
| 6     | `linking`, `graph`                                                     | 0–5         |
| 7     | `contents`, `mention`, `tie`                                           | 0–6         |

No file uses one that uses it. Where two seemed to need each other:

- The `Environment` knows nothing of the lookups: they are functions of a `Site`, a `Want` and the `Environment`,
  and the order in which it is made (borders, then the `ImportMap` with the imports that name themselves located,
  then the `Table`) is `linking::environment`'s, for locating a path is a lookup. The `Modules` are made before it,
  by the `Graph`, which marks test code by them first.
- Inheritance and binding: a type's supertypes are found by looking up the names it extends, and a name inside a type
  needs its supertypes. `Supertypes` is below both lookups and is given how a type name is found (`Look`, a function
  of a `Site`, a `Want` and a `Path`): each lookup gives its own, the global one with the `SourceMap` of the name it
  is looking up. What a type extends is in a file of its family, and the files of one family are modules alike, so
  neither lookup asks the entry `resolve::look`, which uses both. Without it the two lookups and the walk would be
  one knot of files.
- Re-exports: `Place` says what its files declare; following what they pass on is the `Trail`'s.
- A declaration and its members: `MemberMap` and `NestedMap` answer by declaration; the members written elsewhere
  (`impl Wallet`, Go's receivers) are found from the owners in each declaration's `Types` and kept by the `Graph`.

## 4. The main flows

```
Graph::from(code)
  push each file and its declarations, numbered in path order
  Modules::new(files, namespaces); Modules::tests marks the files of test modules, and what they declare
  linking::link(units, modules, packages, aliases), on every core:
    env = linking::environment: Borders (the package of each file, its bound),
          ImportMap (an import naming itself: locate its path, take the file's namespace), PreludeMap, Table
    for each file: its Occurrences, gathered once; found = find(each); signature::of(occurrences, found): the
                   Types of each declaration;
                   references(found, the files it names by path, or a manifest's dependencies)
  write the references and each declaration's Types; what is written for a type elsewhere, from their owners

find(occurrence) = look(Site::of, Want::from) → Resolution, Given → unknown, an import of everything ends `::*`,
                   told(overloads), target(units)

resolve::look(site, want, path)                        # resolve.rs
  where no file is a module:                           global::look
  else:                                                modular::look

modular::look(site, want, path)                        # resolve/modular.rs
  Path:     path::lead, else the first of Module/Siblings that binds it, else a file by its path
  Member:   the first of Body, and where a value fits too, Ancestors
  rooted:   path::lead
  Near:     as a member, else as a value
  else:     local → none; chain = Imports, Module, Siblings, Globs; settle each Binding:
            Declared → it; Imported → path::lead from the import; Globs → open_in:
            the declaration all agree on, else the one that passes something on; Inherited → Supertypes::member
            for each type around; Unknown → unknown; Unbound → next
            nothing: one part → unknown, several → path::lead

path::lead(site, want, path, more)                     # resolve/path.rs: where a path leads
  place = in_namespace (a name in code where a declared namespace is a module: its own namespace first),
          else locate: from the root, from the roots it starts with, beside (by the module system), by alias,
          in a package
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
  nothing found: the files that declare that name or are in that namespace (View::files)

Supertypes::of(type).member(want, language, name)
  each part of the type, each name it extends in order, looked up from outside it: not a type → Unknown; an
  interface a class implements where only the first is a class → skipped; else Known, then its own, once each
```

## 5. Kinds of one thing

The module system is `lang`'s `Here`: `Module` (a file is a module: Rust, Python, JavaScript), `Directory` (Go),
`Namespace` (a declared namespace: Kotlin, Java, PHP), `Nothing` (no file is a module: C#, Scala). It is asked
where it differs: `module::name::of`, `ModuleMap::under`, `Site::start`, `path::in_namespace`, `locate` and
`lead`, `Scope`'s siblings, `QualifiedMap::new`, and `resolve::look`, which hands `Nothing` to `global::look` and
the rest to `modular::look`. A new language of an existing system is data in its definition.

`Scope` kinds share `bind`; `Binding`, `Resolution`, `Target`, `Outside`, `Relay`, `Supertype` and `Member` are
closed sums: one more case changes only those that branch on it.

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
- The caches of the lookups are not the `Environment`'s. What imports of everything give a name was kept by file
  though no lookup was slower than about half a second without it on the largest of fifteen projects: it is not
  kept. What an import of everything is of is kept by the lookup where no file is a module for the one name it
  looks up, by the file that asks, for it is that lookup's guard against a cycle too.
- The trail through re-exports asks once how a file passes a name on (`Relay`), but `follow` and `passed` stay two
  walks: `follow` starts at the file and needs all that answer to agree, `passed` starts at the innermost module
  written in the file and takes all that give the name, or the one import of everything that passes something on.
  One walk would answer differently where these differ.
- The package entry and what a package offers are asked of `Modules`, which answer them with its map; it is given
  the `Units` to find a file by its path, and keeps no borrow of them, so that the `Graph` can mark test code by
  the modules before linking reads the files.
- The package a file is in is its manifest's own, else the nearest of its language; of two as near, the first, as
  the lookups had it (the graph's own answer took the last).
- Clusters are Leiden over the sure ties, each pair weighed by the square root of its count, with a seed: the
  requirements leave the method open, and this is today's answer.
- What every file of a package imports is kept by the directory of the package each file is in.
- `qualified.rs` (`View`, `Match`) is beside `global.rs` and `modular.rs` in `resolve/`, not under it: the layout
  of a crate holds one directory below `src`, and no deeper.
- A file under another is a part of it, which the other uses: the cycles rule counts `mod` as a use, so a child
  that used its parent would be in a circle with it. So what is made from a declaration or from the files is not
  below them: the files' text is `contents.rs`, not `file/text.rs` (as a reviewer asked twice), for it reads
  every `File`; so is `tie.rs`, not `file/tie.rs`, for a `Tie` is counted from every `Reference` and `File`, and
  is every user's word; and the `Types` are found in `linking.rs`, by the pass that finds what names are, while the
  `Types` themselves are in `declaration.rs`, a part of the `Declaration`: finding them looks names up in the
  `Environment`, which reads every `Declaration`.
- `holding`, the package a file is in, is in `resolve/borders.rs` with `Borders`, which finds each file's package
  by it: only linking and resolution use them, through the `Environment`, and the `Graph` asks `holding` there.
  `package.rs` promised a package, which is `packaging`'s.
- `Occurrence` is `resolve/occurrence.rs`, beside `Site` and `Want`, which are made from it: it is what a lookup
  looks up. In `linking/`, with the pass that looks it up, it made `linking` and `resolve` use each other.
- The searchable text of a declaration (`Document`: its title, its name with the one around, and its lines) is the
  store's (`store/src/document.rs`, beside its search, embedding and `Snapshot`, which all read it), as are the words of a document and of a question (`Terms`: a title
  counted three times, then the text, `store/src/search/terms.rs`): the store's search and embedding are their only
  users. Graph gives them the files' text through `graph::contents::read`, the one public module of the crate:
  `text.rs` said too little, and shadowed the `text` package inside the crate.
- Where a written path leads, where files are modules, is `resolve/path.rs`, path resolution, a kind of name
  resolution: `resolve/module.rs` would sit beside `src/module/`, the modules of the project, with another meaning.
  A parameter that holds the written path is called `path` too: `path::lead(env, site, want, path, more)`.
- `Role` (value, type, member, member-or-value, path) is `lang`'s word for the same cases, and `Want` is a `Role`
  with the arity what is named must have. Both are in `resolve/role.rs`, the file named for the role; the pair keeps
  its name, for no word of the field for a role with an arity is free here (`Kind` is a declaration's, `Space` a
  local's, `Position` a byte's, `Use` a reference's).
- The path aliases are held by `Borders` and asked `aliased(language, file, text, find)`: `locate` already takes five
  things, and the two that ask find different things by an alias (a module's files, a file by its path). A type of
  their own was taken out in an earlier round, having nothing of its own.
- `Units` holds the files and declarations it was made of, not the `Graph`: the `Graph` is made by `linking`, which
  reads the `Units`, so a `Units` of the `Graph` would make a circle of files. `Graph::file` and
  `Units::get_by_path` are each one binary search of the files by path.
- A file is a `FileId` (`file.rs`, beside `File`), its place among the graph's files, in this crate and in those
  that read the `Graph`. It was a bare `u32`, which a line, a count and a declaration's number are too: a function
  that took a file took any of them, and only its name said which. A file's place is the graph's own, not a place
  in a text: it is not `position`'s.
- Every line is a `position::Line`, a `Reference`'s too. So `Reference` and `sdk::Reference`, what a rule is told of
  one across `rule.wit`, have four fields of one name and type, and `twins` finds them one type written twice. They
  are the two ends of the contract: a rule runs as WASM and cannot take graph. A `linter:allow twins` on
  `sdk::Reference`, where the finding stands, says so.
- `Site` holds the `Units`, not the `Environment`: a site is made while the `Environment` is not yet, to locate an
  import that gives what the imported file calls itself.
- What several imports of everything give a name is decided by each lookup its own way: `open_in` takes the
  declaration all that find one agree on, else the one that passes something on from outside; `elsewhere` the
  declaration they agree on, of those that find one; `nested` asks that the whole names agree too, for one name in
  several files is one. One rule would answer differently where these differ.
- `Borders` is one type, though its bounds and its packages are asked apart: both are what the code of a file may
  reach, and graph's own `Packages` had the name of `packaging`'s.
- `ModuleMap` (`module/map.rs`) keeps its name, though a reviewer asked for `module::Family`: it wraps a map, the
  files of each module by its name, and a type that wraps a map is named by what it holds, with `Map`.
