# Reading a language: concepts

A **definition** says how a language is written. Loaded with its grammars, it is a **language**. A language reads a
**source** into a **unit**: what one file says, in words that are the same for every language. Everything that
differs between languages is in the definition, as data. No language is code.

## 1. The concepts

Lines are counted from 1, bytes from 0. "Gives" means "returns", "or none" means an `Option`, and every list keeps
source order.

### Primitives (values, layer 0)

| Name | What it is | Holds | Asked |
|---|---|---|---|
| `Point` | a place in a text | line, byte | — |
| `Span` | a run of bytes | start, end | `holds(byte)` |
| `Lines` | a run of whole lines | first, last | `count()`, `holds(line)`, `meets(lines)` |
| `Text` | a file's text with its line starts known | bytes, line starts | `lines(span)`: a span that ends with a line break ends on that line; `point(byte)`; `all()`: its `Lines` |
| `Name` | a name as written | text | `written(text, marks)`: the text without the marks at its ends and without spaces |
| `Arity` | how many generic arguments a name is written with | `Counted(n)` or `Untold` | — |
| `Root` | what a path starts with | `Source` (the package's), `Here`, `Parent`, `Absolute` (a leading joint: `::a`) | — |
| `Path` | names joined, after the roots it starts with | roots (each its word and `Root`), parts (`Name`s) | `parts()`: words, roots first; `unrooted()`; `is_rooted()` |
| `Kind` | what a declaration is: `File`, `Module`, `Class`, `Struct`, `Union`, `Interface`, `Trait`, `Impl`, `Enum`, `EnumMember`, `TypeAlias`, `Function`, `Method`, `Field`, `Constant`, `Variable`, `Macro` | — | `word()`, `from(word)` or none, `has_members()`: `Class` to `Enum` |
| `Shape` | what a piece of code is: `Branch`, `Arm`, `Match`, `Loop`, `Closure`, `Call`, `Return`, `Literal`, `Comment` | — | `word()`, `from(word)` or none, `has_text()`: `Call`, `Literal`, `Comment` |
| `Role` | what a node of syntax is | `Kind(k)` or `Shape(s)` | `from(word)` or none |
| `Address` | where a module is | `Url(text)` or `Relative(path from the definition)` | — |
| `Digest` | what a module's bytes hash to | hash | `of(bytes)` |
| `Extension`, `Glob`, `Rule` | a file's last extension; a file pattern; a rule's id | text | — |

### Paths, imports and let-offs (modules `path`, `import`, `suppression`)

- **`PathSyntax`** — how a language writes a path to a thing. Holds the joint (`::`), the member joint (the joint
  where none is said), the root words and the `Root` each is, whether a leading joint is `Absolute` (not where every
  file stands for its directory), and the generic opener, or none. Asked `read(text) -> Path`: split at either joint,
  root words first; `member_joint()`; `generic(text) -> (text, Arity)`: the text before the opener, and `Counted`
  the arguments parted by `,` at the first depth (0 with no opener in the text); with no opener in the language,
  the text whole and `Untold`.
- **`Specifier`** — one thing an import names, groups spread. Holds a `Path`, a `Pick` and a `Given`. Asked
  `aliased(name)`, `opened()`, `but(names)`: the same specifier with an alias, picking everything, leaving those out.
- **`Pick`** — what an import takes from what its path names: `One` (the path's last part, of the module before it,
  or the module itself: who finds meanings decides), `Everything`, `EverythingBut(names)`.
- **`Given`** — the name an import gives: `Name(name)`, `Declared` (what the imported file says it is), `Everything`,
  `Nothing` (it only loads the module).
- **`ImportSyntax`** — how a language writes an import: keyword, alias word, group marks (open, part, close), the
  word for everything, the word for nothing as an alias, the word for the module itself, the `Bare` rule, and the
  name of a file's nameless export. Asked `read(text, paths) -> Specifiers`:
  - the keyword dropped; `a, b` two; groups spread with their prefix; `a::{self}` is `a`;
  - an alias gives `Name(alias)`; one equal to the word for nothing gives `Nothing`, and in a group with the word
    for everything is left out of it (`a.{b => _, _}` is `EverythingBut([b])`, giving `Everything`);
  - the word for everything picks `Everything` and gives `Everything`;
  - a name in a group gives `Name(itself)`; a path outside a group gives by the `Bare` rule: `Last` its last part;
    `Declared`; `First`: `import a.b` is two specifiers, `a.b` giving `Nothing` and `a` giving `Name(a)`.
- **`Bare`** — the name an import without alias or group gives: `Last`, `First` or `Declared`.
- **`Suppression`** — a comment that lets findings off. Holds rules, why (the text after `--`, empty where none) and
  a `Reach`: `File` or `Lines(lines)`. `Suppression::read(comment, closing, lines)` or none: after its marks the
  first line starts `linter:allow` (reach the given lines) or `linter:allow-file` (reach `File`), then rules parted
  by commas or spaces; the closing is no part of it. Asked `holds(rule, lines)`: the rule is among its rules, and
  its reach is `File` or meets the lines. **`Suppressions`** answer `holds(rule, lines)`: any of them holds.

### The definition (module `definition`)

- **`Definition`** — a language's definition file (TOML), read whole and checked, with no grammar loaded. Holds a
  name, a family (its name where none is said), the `Grammars`, `Layout`, `Packaging` or none, `ModuleSystem`,
  `PathSyntax`, `ImportSyntax` and `Query`. Asked `reads(path)` (by its last extension), `extensions()`,
  `packaging()`, `library()` (`std` of its packaging, or none), and through `query.coverage` what it lacks and
  cannot count. `Definition::read(text) -> Definition | DefinitionError`.
- **`DefinitionError`** — why a text is no definition: `NotADefinition(why)` (not TOML, a field missing or of no
  case, an extension read by two grammars), or `MissingIsNoWord(language, word)`.
- **`Grammar`** — one grammar of the language: its `Address`, `Digest`, the extensions it reads, and query text of
  its own. **`Grammars`** answer `by_extension(extension)`.
- **`Layout`** — how a language's files lie on disk. Holds the `InstalledMark`s (`Directory(name)` or
  `Holding(file name)`; none where nothing marks one), the globs of test files from their package, and the name
  endings that only say what is in another file (`.d.ts`). Handed on: who finds files asks it nothing but these.
- **`Packaging`** — how a language's packages are written down. Holds the manifest's `Glob`, the workspace's, the
  lists of files that name files of the project (in a list one stands for another; an earlier list comes first), the
  reader module's `Address` and `Digest`, and `std`. Handed on; it reads nothing itself.
- **`ModuleSystem`** — the language's rules for what a module is and holds. Holds:
  `here` (`Here`: `Namespace`, `FileModule`, `Directory`, `Nothing`); `directory_files` (`Every` or `Named(names)`);
  `endings` (what a path may end in and still be the module); `inheritance`; `outer` (what module `a.b` has of `a`:
  `Nothing` or `Everything`); and one yes-or-no each: a name in a module may be a module, what a file imports can be
  imported from it, importing everything hides what is beside the file, a type may be written in parts,
  `Wallet<T>` is another than `Wallet`, a method called as its type makes it, a name may mean the type of what is
  called so. Asked `nests()`: `here` is `FileModule` (`models.rs` has `models/`); `every_file_is_directory()`.
- **`Inheritance`** — from which types a type extends it has names: `None`, `Each`, `FirstOfClass` (a class the
  first, a struct none). Asked `gives(kind, supers) -> supers`.
- **`Query`** — the patterns and what is said beside them. Holds the language's pattern text, the `Coverage`,
  whether functions are written in clauses, the marks a name may stand between, what closes a comment. Asked
  `with(grammar)`: its text with the grammar's own after it, so the grammar's patterns come last and count.
- **`Coverage`** — which roles a language has no syntax for, and which kinds it cannot see all of. Asked
  `lacks(role)`, `complete(kind)`.
- **`Capture`** — one word of the query's closed vocabulary: `Role(r)`, one case for each other word of the
  requirements, and `Own` for words starting `_`. `Capture::from(word)` or none. What each fills is in §4.

### The unit (module `unit`)

Ids are places in their list: `DeclarationId`, `PieceId`. Nothing here knows a language.

- **`Declaration`** — one thing a file declares; the file is the first. Holds kind, `Name`, `Lines`, parent (none
  for the file), whether it can be named from outside, `Test` (`Marked`, `Within`, `No`) and its test lines,
  `Parameters`, what it returns or its field's type (a `WrittenType` or none), owner (`Path` as written, or none),
  supers (`Path`s), derives (`Path`s), attributes (text). Asked `size()`: its lines but its test lines.
  `Declaration::bare(kind, name, lines)` makes one with nothing else, as for a manifest.
- **`Parameter`** — one name a function takes: a name or a pattern, and its `WrittenType` or none.
- **`WrittenType`** — a type as written: its text, and its `TypeRef` or none (`&Wallet` has one, `Vec<Wallet>` none).
- **`TypeRef`** — the one type a written type is of: a `Path`, and `At(point)` or `InWords` (`"Wallet"`).
- **`Piece`** — one piece of code: shape, parent piece or none, declaration, `Lines`, whether an attribute says it,
  text or none.
- **`Reference`** — a name used: declaration, `Point`, `Path`, `Sought` (`Value`, `Type`, `Member`,
  `MemberElseValue`), the declaration it is looked up from, `Arity`.
- **`Import`** — one specifier as a file writes it. Holds the `Specifier`, the declaration it is in, whether it is
  test code, whether who imports the file has its names too, whether every file of the package does. Asked
  `picks()`, `given()`, `left_out()`, `path()`; the names a file's imports give are those whose `Given` is not
  `Nothing`.
- **`Local`** — a name a declaration gives of its own: declaration, `Name`, `Space` (`Value` or `Type`), and the
  `Span` where it holds.
- **`Export`** — a declaration exported as other than its name: declaration, and `As(name)` or `Nameless`.
- **`Include`** — a file named by path: the path as written, and its `Point`.
- **`Namespaces`** — the namespaces a file is in, outermost first, each a `Path`. Asked `file()`: the first.
- **`Unit`** — what one file says, as a compiler's compilation unit: `Declarations`, `Pieces`, `References`,
  `Imports`, `Locals`, `Exports`, `Includes`, its test modules (`DeclarationId`s), `Namespaces`, `Suppressions`, and
  the first line that did not parse, or none. Each list is its own entity's.
- **`Declarations`** — a file's declarations in order of start. Asked `children(id)`, `around(id)` (outermost
  first), `join_clauses()`, `count_tests()`.
- **`Units`** — many units numbered as one list. `add(unit)` shifts every id of the unit by the declarations and
  pieces already held and keeps it; a `File` declaration starts each. Asked `declaration(id)`, `piece(id)`,
  `unit_of(id)`: the unit whose ids hold it.

### The language (module `language`)

- **`Runtime`** — the one runtime all modules run in. Given.
- **`Module`** — bytes, with the `Address` and `Digest` they came by. **`ModuleMap`** finds them by address. Given.
- **`Tree`** — a grammar's syntax tree of one text. Asked for nodes, their spans, kinds, children, next sibling,
  `first_error()`: the first and innermost node that did not parse, or none.
- **`Matches`** — what a query found in a tree, in query order: each a pattern number and its `(Capture, node)`
  pairs.
- **`Dialect`** — one grammar loaded with its query compiled: `.tsx` is a dialect of TypeScript. Holds the `Grammar`
  and the compiled patterns, their capture words decoded once. Asked `parse(text) -> Tree` or none (it gave up),
  `matches(tree)`, `captures()`. Immutable; each parse makes its own parser, so one dialect serves many threads.
- **`Language`** — a definition with its dialects loaded. Holds the `Definition` and a `DialectMap` by extension.
  Asked `definition()`, `reads(extension)`, `dialect(extension)` or none.
- **`LoadError`** — why a language did not load: `Definition(DefinitionError)`; by the language's name and the
  grammar's address, `WrongDigest`, `NotAGrammar`, `QueryMisfits(at)`, `UnknownCapture(word)`; by its name and a
  role, `Uncovered`, `CoveredAndMissing`.

### Reading (module `reading`)

- **`Source`** — a file to read: name and `Text`. Asked `extension()`, `stem()`: its name without the last extension.
- **`RoleMap`** — what each node is, as a `Role`: the last claim of the query, unless an `@not` after it took it
  back. Asked `role(node)` or none.
- **`Outline`** — the declarations of a file as a tree of nodes, the file at its root, with the nodes captured as
  attributes. Nodes of a declaration role that end on one byte are one declaration, the innermost. Asked
  `declaration_at(node)` (the innermost that holds it), `following(node)` (the next sibling, attributes skipped, or
  none), `next_after(node)` (`following`, where it is a declaration; else none), `ended_by(node)` (the declaration
  whose last child it is, or none), `type_around(node)` (the innermost around it whose kind has members, or none).
- **`ReadError`** — why a file was not read: `NoGrammar(extension)`, `GaveUp`.
- **`read(language, source) -> Unit | ReadError`** — the one verb of the package.
- **`Specimen`** — the one program a language comes with, and the unit every language reads it as, less what its
  `Coverage` lacks. Used by tests only.

## 2. How the smaller make the larger

```
Language
├── Definition
│   ├── Grammars ── Grammar ── Address, Digest, Extension
│   ├── Layout ── InstalledMark, Glob
│   ├── Packaging ── Glob, Address, Digest
│   ├── ModuleSystem ── Here, Inheritance ── Kind
│   ├── PathSyntax ── Path ── Root, Name;  Arity
│   ├── ImportSyntax ── Specifier ── Path, Pick, Given;  Bare
│   └── Query ── Coverage ── Role
└── DialectMap ── Dialect ── Grammar, Module, Runtime;  Tree, Matches ── Capture

Units ── Unit
         ├── Declarations ── Declaration ── Name, Lines, Test, Parameters ── Parameter ── WrittenType ── TypeRef
         ├── Pieces ── Piece ── Shape, Lines
         ├── References ── Reference ── Path, Point, Sought, Arity
         ├── Imports ── Import ── Specifier
         ├── Locals ── Local ── Name, Space, Span
         ├── Exports, Includes, Namespaces ── Path
         └── Suppressions ── Suppression ── Rule, Reach ── Lines
```

## 3. The order

| Layer | Module | Uses |
|---|---|---|
| 6 | `specimen` (tests) | reading, unit |
| 5 | `reading`: Source, RoleMap, Outline, ReadError, `read` | language, definition, unit, 2, 1, 0 |
| 4 | `language`: Runtime, Module, Tree, Matches, Dialect, Language, LoadError | definition, 0 |
| 3 | `definition` · `unit` | 2, 1, 0 — and not each other |
| 2 | `import` | path, 0 |
| 1 | `path` · `suppression` | 0 |
| 0 | the primitives, one file each at the crate's root | nothing |

What needs what, beyond its own fields' primitives: `ImportSyntax` → `PathSyntax`, `Specifier`; `Definition` →
`Grammars`, `Layout`, `Packaging`, `ModuleSystem`, `PathSyntax`, `ImportSyntax`, `Query`; `Query` → `Coverage`;
`Import` → `Specifier`; `Unit` → every list of the unit, `Suppressions`; `Units` → `Unit`; `Dialect` → `Grammar`,
`Query`, `Module`, `Runtime`, `Capture`, `Tree`, `Matches`; `Language` → `Definition`, `Dialect`; `RoleMap` →
`Matches`; `Outline` → `Tree`, `RoleMap`; `read` → `Language`, `Outline`, `Unit`, `Suppression`; `Specimen` → `read`,
`Unit`, `Coverage`.

There is no circle. The unit holds no language, so a unit can be made, joined and asked with no grammar: the
definition and the unit sit side by side. A tree and its matches are what a dialect gives, so they sit with it and
the reader is above them. `ImportSyntax` gives `Specifier`s and knows no unit; the unit's `Import` holds one. A
suppression is read from a comment's text and its closing marks, not from the query. The `Outline` is built from the
`RoleMap`, which is built from `Matches`; none asks back. Each module of the table is a module of its own; layer 0
is not.

## 4. The main flows

```
load(text, modules, runtime) -> Language | LoadError:
    definition = Definition.read(text)                        -- or Definition(error)
    for grammar in definition.grammars:
        module = modules.get(grammar.address)
        if Digest.of(module) != grammar.digest: refuse WrongDigest
        dialect = Dialect.load(runtime, module, definition.query.with(grammar))
            -- NotAGrammar; QueryMisfits; a word Capture.from gives none for: UnknownCapture
    for role in every Kind but File, and every Shape:
        captured = any dialect.captures() holds Role(role);  missing = definition.query.coverage.lacks(role)
        if !captured and !missing: refuse Uncovered;  if captured and missing: refuse CoveredAndMissing
    return Language(definition, dialects)

read(language, source) -> Unit | ReadError:
    dialect  = language.dialect(source.extension())           -- none: NoGrammar
    tree     = dialect.parse(source.text)                     -- none: GaveUp
    matches  = dialect.matches(tree)
    roles    = RoleMap.of(matches)
    outline  = Outline.of(tree, roles, matches)
    d = language.definition();  paths = d.paths;  query = d.query

    declarations = [Declaration.bare(File, Name.written(source.stem(), []), source.text.all())]
    for node in outline, in order of start:
        marks = captures of the matches whose @of or role names node, else whose outline.declaration_at is node;
                each said once
        for each @name of node's match (what is taken apart gives one each):
            name   = Name.written(paths.generic(text)[0], query.marks)
            lines  = source.text.lines(node to the end of its @rest)
            public = the last of @public and @private; else not public
            parameters = each @param whose outline.declaration_at is node, not inside another @param;
                         one per name it holds (`a, b int` two), each with WrittenType(@param.of)
            returns    = WrittenType(@returns or @type, with @returns.of)
            owner  = paths.read(@owner of node or of a declaration around it),
                     else the name of outline.type_around(node)
            supers = paths.read(each @implements);  derives = paths.read(each @derives)
    each @attribute, @derives, @test outside the declaration it marks goes to outline.next_after(mark),
        else outline.ended_by(mark), else nowhere
    if query.clauses: declarations.join_clauses()             -- neighbours of one kind, name and parameter
                                                              -- count: the last's end, all attributes, the first's parameters
    declarations.count_tests()                                -- @test is Marked; what it holds is Within;
                                                              -- each counts the lines of the outermost test code in it

    pieces = for node with a Shape role, in order of start:
        an Arm that holds only a Branch, and that Branch, are no pieces: its arms are the outer Branch's
        Piece(shape, the innermost piece around it, outline.declaration_at(node), lines,
              whether an @attribute marks it, text where shape.has_text())
            -- a Call: what is called, up to its arguments, paths.read(…).unrooted(), spaces one;
            -- a Literal or Comment: trimmed

    references = for the widest @reference of each syntax, not inside an @name, @local or @import:
        path   = paths.read(paths.generic(text)[0]);  of `a::b::c` captured in parts only the whole
        sought = by the suffix: none Value, .type Type, .member Member, .near MemberElseValue;
                 Value under @given is MemberElseValue
        from   = inside an @implements: the parent of outline.type_around(node); else outline.declaration_at(node)
        arity  = Counted(the @arguments in it), else paths.generic(text)[1]
      and in each @tokens, every run of names joined by the joint: Type
    imports = for each @import:
        for specifier in d.imports.read(text, paths), with @alias, @open, @but of its match applied:
            Import(specifier, outline.declaration_at(node), test = an @test marks it or its declaration is test,
                   shared = @shared, passed = @passed)
    locals = for @local (Value) and @local.type (Type):
        Local(outline.declaration_at(node), name, space,
              Span(end of @locals.since, else the declaration's start; start of @locals.until, else its end))
    exports      = Export(declaration of the match, As(@export)) and Export(…, Nameless) for @nameless
    includes     = Include(text of @import.file, source.text.point(start))
    test modules = the declarations @test.module names
    namespaces   = paths.read(each @namespace); one inside another is joined to it where d.modules.here is Namespace
    suppressions = for piece of Shape Comment:
        reach = its own line where code is before it on that line;
                else from it to the end of outline.following(comment); its own line where none follows
        Suppression.read(text, query.closing, reach)
    broken = the line of tree.first_error(), else of the first @broken node roles.role gives none, else none
    return Unit(…)

Units.add(unit):    shift every DeclarationId by declarations held, every PieceId by pieces held; keep the unit
lets off(units, file, rule, lines):  units.unit_of(file).suppressions.holds(rule, lines)
size(declaration):  declaration.lines.count() - declaration.test_lines
```

## 5. Where the cases differ

- **Languages** share all the code; each is a definition file, its grammars and its `Specimen`. One more is one
  more definition, and nothing else changes.
- **Grammars of a language** are `Dialect`s: all share the language's query; each adds its own, read after it.
- **Kinds and shapes** are cases of `Kind` and `Shape`, each with its word. One more is one case and its word;
  every definition must then capture it or say it lacks it, as the requirements ask: that is the price of exact.
- **Captures** are cases of `Capture`, decoded in one place; one more is one case and what it fills in `read`.
- **Root, Here, Inheritance, Bare, Pick, Given, Sought, Space, Reach, Test, InstalledMark, Address, Arity, the
  errors** are closed sums: each case holds what it needs, and none holds what it cannot have. One more is one case
  where its word is read.

Decided where the requirements leave it: the definition is TOML; an unmarked declaration is not public, and of
`@public` and `@private` the last counts; `@of` names the declaration a match's captures are said of; `@rest`
carries a declaration's lines to its end; `@type` is a field's type as `@returns` is a function's; `@alias`,
`@open` and `@but` give an import what its text does not; `@arguments` counts a reference's arity; `@shared` is
re-exported, `@passed` is package-wide; a whole-file suppression holds for every finding of its rules; `outer` has
two cases, `Nothing` and `Everything`; a file's namespace is the first it is in; every branch of `#if … #endif` is
read because the grammar keeps them all, which is why a grammar update is judged by it; the specimen is checked by
tests, not at load.
