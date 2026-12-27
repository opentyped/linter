# Reading a language: concepts

A **definition** says how a language is written. Loaded with its grammars, it is a **language**. A `Parser` reads a
file of a language into a **unit**: what one file says, in words that are the same for every language. Everything
that differs between languages is in the definition, as data. No language is code.

## 1. The concepts

Lines are counted from 1, each a `position::Line`, bytes from 0. "Gives" means "returns", "or none" means an `Option`, and every list keeps
source order.

### A file's text (module `text`, layer 0)

The places in a file's text are of no language, and are `position`'s: a `Point` (a line and a byte), a `Span` and
`Spans` of bytes, `Lines`. What is lang's own is the file's text, and where a node of its tree is in it: `text.rs`.

| Name | What it is | Holds | Asked |
|---|---|---|---|
| `Text` | a file's text (the crate's own) | the text | `text(node)`; `flat(node)`: on one line, by `text::flat`; `called(call, arguments)`: what a call calls; `starts_line(node)`; `lines()`: all its lines, one where it has none |
| `point` | where a node starts | — | `point(node)`: a `Point` |
| `lines` | the lines of a node | — | `lines(node, last)`: `Lines` from a node to the end of another; what ends with a line's break ends on that line |

A node's line is its `Point`'s. A name of a declaration, an extension, a glob and a module's address are text:
nothing is asked of them here but their text. A module's digest is a `hash::Sha256`, read when its definition is,
in either case as a person writes it (`definition::digest::written`, by `FromStr`), so that one misspelt is refused
then and not when its module loads.

### The unit (module `unit`, layer 1)

A declaration is known by its **`DeclarationId`**: its place among its file's, the file `FILE`, 0. Nothing here
knows a language. The crate's root gives the unit's entities (`Unit`, `Declaration` and its id, `Piece`,
`Reference`, `Import`, `Include`, `Comment`); each part is read through the module of what holds it, in that one's
file: `unit::declaration::{Kind, Test, Signature, Param, WrittenType}`, `unit::piece::Shape`,
`unit::reference::{Role, Start}`, `unit::import::Binding`, `unit::locals::Space`, and the unit's own
`unit::{Name, Links, LocalMap, ExportMap, Renumber}`.

- **`Kind`** — what a declaration is: `File`, `Module`, `Class`, `Struct`, `Union`, `Interface`, `Trait`, `Impl`,
  `Enum`, `EnumMember`, `TypeAlias`, `Function`, `Method`, `Field`, `Constant`, `Variable`, `Macro`. Its word
  (`<&str>::from`, `parse`), every one (`VARIANTS`); `is_type()` (`Class` to `Enum` but `Impl`), `is_callable()`
  (a function or method), `is_member()` (a field or an enum's member).
- **`Shape`** — what a piece of code is: `Branch`, `Arm`, `Match`, `Loop`, `Closure`, `Call`, `Return`, `Literal`,
  `Comment`. Its word, every one.
- **`Declaration`** — one thing a file declares; the file is the first. Holds its parent (none for the file), `Kind`,
  name, `Lines`, `lead` (the line it starts on with the comments and attributes right above it; its first where
  there are none), whether it can be named from outside, its **`Test`** (`All`: it is annotated, or in what is;
  `Part(n)`: so many of its lines are), its `Signature`, its attributes. Asked `is_test()`, `size()` (its lines but
  its test lines). `Declaration::bare(kind, name, lines)` is one with nothing else, as a manifest.
- **`Signature`** — what a declaration says beside its name, as written: its `Param`s, what it returns or its
  field's type, the one type that is by its name (`makes`), its owner, and what it is by declaring it
  (`implements`: what it extends and what an attribute derives, in the order written).
- **`Param`** — one name a function takes: a name or pattern, its **`WrittenType`** or none (its text, and its `Span`
  where it has no text in it: else it may be a type in words), and the one type it is of by its name (`of`: of
  `&Wallet`, `Wallet`; of `Vec<Wallet>`, none).
- **`Piece`** — one piece of code: `Shape`, the piece around it (by its place among its file's), the declaration it
  is in, `Lines`, whether an attribute holds it, its text (empty but of a call, a literal or a comment).
- **`Name`** — a name as code writes it, of one part or more (`a::b`), in `unit/name.rs`: its text, what an import
  picks out of where it leads (or none), whether it is from the root.
- **`Reference`** — a name code uses: its declaration, `Point`, `Name`, **`Role`** (what it stands for where it is
  written: `Value`, `Type`, `Member`, `MemberOrValue`: a member, else a value; in that order, where one syntax is
  captured as two, the first counts), where looking it up **`Start`**s
  (`Inside` the declaration, in the `Receiver` of the code it is in, `Outside` it in what it extends), and its arity
  or none.
- **`Import`** — one path an import names: its declaration, `Point`, `Name` (with what it picks out), what it
  `binds`, a **`Binding`** (`Name(name)`; `Root(name)`: `import a.b` gives the module `a`; `Declared`: by the name
  the imported file says; `Everything(but)`), whether it is test code, whether who imports the file has it too
  (`passed`), whether every file of the package has it (`shared`). Asked `bound()`: what the name it binds names.
  Its binding is asked `name()` and `but()`.
- **`Include`** — a file named by its path: the declaration, its `Point`, the path as written.
- **`Links`** — what a file links to before it is looked up: its `Reference`s, its `Import`s (as the query captures
  them), its `Include`s.
- **`LocalMap`** — the names declarations give of their own (by declaration, **`Space`** `Value` or `Type`, and
  name), each with the `Span`s where it holds. Asked `holds(declaration, space, name, byte)`, `names()`.
- **`ExportMap`** — what a file calls itself what it exports as another name, or as none. Asked `get(name)`.
- **`Comment`** — a comment of a file, in `unit/comment.rs`: the line it starts on, its text without what closes it
  (`*/`: the definition says it; what opens a comment it does not, so that is kept), and the `Lines` it is about:
  its own where code is before it on its line or nothing follows it, else from it to the end of what follows it,
  the attributes of what that is left out. What a comment says to a linter (`linter:allow`) is the linter's: the
  host's judge reads it.
- **`Unit`** — what one file says: its `Declaration`s, its `Piece`s, its `Links`, its `LocalMap`, its `ExportMap`,
  the namespaces it is in (each whole, outermost first), its test modules by name, its `Comment`s, and the line of
  its first `error`, the first part that did not parse, or none.
- **`Renumber`** — renumbering what holds numbers of a file's declarations (`unit/renumber.rs`): `after(first)` gives
  the same, each moved by `first`, how many declarations come before the file's. A `DeclarationId`, each kind that
  holds one, `Option`s and `Vec`s of them, `Links`, `LocalMap` and the `Unit` are renumbered; a `Comment` holds
  none. A piece's parent is no
  declaration, and stays.

### The definition (module `definition`, layer 2)

The definition's types are the tables of its file, for that file is written by people, and specs name such files.
The code takes the file's word where it is a good noun (`query`, `text`, `roots`, `scope`, `types`, `package`).
Where the file's word is an adverb or a participle, or means another thing in this crate, the code keeps its noun
and the field reads the file's word (`#[serde(rename)]`): published languages are written in it. The root gives the
`Definition`; its parts are `definition::{ModuleSystem, Packaging, Scope}` and its own `Grammar`, `Query` and
`Capture`, theirs `definition::modules::{Anchor, Home, Spelling, Naming}` and
`definition::scope::{Inheritance, Nesting, Typing}`.

- **`Definition`** — a language's definition file (TOML), read whole with `parse()` (`FromStr`), with no grammar
  loaded. Holds a name, the name endings that only say what is in another file (`aside`), a family, the
  `Grammar`s, what a directory of installed code is known by, the globs of test files, the `ModuleSystem`
  (`modules`, the file's table `imports`), its `Packaging` or none, and its `Query`. Asked `family()` (its name
  where none is said), `reads(path)` (by its last extension), `lacks(word)`, `tells(kind)`. Shown with `{}`
  (`Display`): what it is for who writes a spec, from its grammars, its `Packaging` and its `Query`.
- **`Grammar`** — one grammar: its module's address, its digest, the extensions it reads, and query text of its own.
  Asked `reads(extension)`. The crate's own: who loads a language is given each module's address and digest.
- **`ModuleSystem`** — how imports become files, and how paths are written: the joint (`separator`), the words a
  path may start with (`roots`) and the **`Anchor`** each is (`Package`, `Home`, `Parent`; the file writes `here`
  for `Home`), the file's **`Home`** (`home`, the file's `here`: `Namespace`, `Module`, `Directory`, or `Nothing`,
  written `anywhere`: no file is a module), the file names that stand for their directory, whether a name in a
  module may be a module, whether what a file imports can be imported from it, the endings a path may have and still
  be the module, its **`Scope`** and its **`Spelling`** (the file's `names`). Asked `has_file_modules()`
  (`models.rs` has `models/`), `has_directory_modules()` (a directory's files are one), `member()` (the member
  joint), `plain(name)` (without generic arguments), `arity(name)` (how many, where the language tells them apart),
  `split(path, joint)` (anchors first), `unrooted(path)` (without a leading joint, and whether it had one; not where
  every file is its directory).
- **`Scope`** — what a name may be besides what is imported by it: its **`Inheritance`** (`inheritance`, the
  file's `inherited`: `Nothing`, `All`, `First`: a class the first, a struct none; asked `of(kind, supers)`), its
  **`Nesting`** (`nesting`, the file's `around`), what a module written inside another has of it (`Said`,
  `Nothing`, `All`), whether importing everything hides what is beside the file, whether a type may be written in
  parts, and **`Typing`** (`types`): whether `Wallet<T>` is another than `Wallet`, a method called as its type
  makes it, a name may mean the type of what is called so.
- **`Spelling`** — how an import's text is written: the member joint, keyword, alias words, group marks, the words
  for everything (as an alias, for nothing), the generic opener, the word for the module itself, its **`Naming`**
  (what an import is called where its text says nothing: `Last`, `First`, `Declared`, the file's `inside`), and the
  name of a file's nameless export; that name alone is read outside the crate.
- **`Packaging`** — how a language's packages are written down: manifest, workspace, the lists of files that name
  files of the project, the reader module and its digest, and its `library`. Handed on; shown with `{}`.
- **`Query`** — the language's query: its `text`, patterns whose captures say what each syntax is, and what is said
  beside it: the kinds and shapes it has no syntax for (`without`), the kinds it cannot see all of (`partial`),
  whether functions are written in clauses, the marks a name may stand between, what closes a comment. Asked
  `unmarked(name)`: without those marks and spaces. Shown with `{}`: what a rule cannot ask of it.
- **`Capture`** — one word of the query's closed vocabulary, in `definition/capture.rs` beside the query it is a
  part of: `Kind(k)`, `Shape(s)`, `Local(space)`, `Reference(role)`, one case for each other word, named for it
  (`ReturnsOf` for `@returns.of`, `LocalsSince` for `@locals.since`) but where the word is no noun (`Receiver` for
  `@given`) or the unit has the thing's name (`Include` for `@import.file`), and `Own` for words starting `_`. Read
  with `parse()` from one table of words, `WORDS`, else a kind, else a shape; asked `says()` (said of a
  declaration), `annotates()` (an attribute, a derive, a test annotation: of what it is written on), `claims()`
  (what a later `@not` takes back).

### The language (module `language`, layer 3)

- **`Language`** — a definition with its grammars loaded. Holds the `Definition` and a `Dialect` for each grammar, in
  the grammars' order. `Language::new(engine, definition, load)` loads each grammar's module from what `load` gives
  for its address and digest. Asked `dialect(extension)`: that of the grammar that reads it.
- **`Dialect`** — one grammar loaded with the language's query and its own after it, so its own patterns come last
  and count: `.tsx` is a dialect of the language of `.ts`. Holds the grammar, the compiled query, and the `Capture`
  of each capture word. Asked `covers(definition)`: every kind but the file and every shape is captured or lacked,
  not both, and what is lacked is a kind or shape.

### Reading (module `reading`, layer 4) and the parser (layer 5)

- **`Parser`** — one tree-sitter parser with its WASM store, kept by who reads many files on one thread, for a grammar
  takes longer to load into it than most files to read. `read(language, name, text) -> Unit`, or why not: no grammar
  of its extension, or the parse given up.
- `reading::read(definition, dialect, tree, text, stem) -> Unit`: the one verb of the module, its steps below. Each
  step that asks how the language is written is given the `definition`, or the part of it it asks.
- **`Match`** — what one pattern matched: its captures. Asked `get(capture)` (the first), `has`, `last(node)` (the
  node, or the `@rest` after it that ends last), `bytes(node)`.
- **`Matches`** — every match of a dialect's query in a tree, in query order, without what an `@not` takes back:
  `Matches::of` drops what a capture claimed of a node (`claims()`) before the last `@not` on it, and the `@not`s.
  Asked `captured(capture)` (each match's first), `captures()` (every one), `said()` (what is said of declarations
  in the order written, the parameters of a parameter left out), `references()` (each match's first of each role,
  in the order they start: of one syntax that patterns see less and more of the widest, of as wide the first
  `Role`, and no part of a wider one captured too; decided in one sort), `spans(capture)`.
- **`Region`** — a stretch of syntax the query gives one meaning (a kind, or a shape), from the node to what it ends
  with, each under the innermost that holds it, keeping the match that found it: of one node to one end, the last
  pattern's claim.
- `annotation::written_on(annotation, declares)` — what an annotation (an attribute, a derive, a test annotation)
  is written on: the declaration it stands before or is the first part of, else other syntax it stands before;
  where nothing follows it, what what holds it is written on. `annotation::siblings(node)`, the named siblings after
  a node but extras, which an annotation or a comment stands before.
- `test::test_code(matches, declares)` — the `Spans` of what test annotations are said `@of`, else written on;
  `test::test_modules`, those of the file's modules in files of their own.
- **`Declarations`** — the declarations while they are read, each with the `Span` it is on (a `Declared`, in the
  same file), and the one map from a node to the declaration it declares (`by_node`), renumbered where clauses are
  joined, so it stays true. Made by `Declarations::read(definition, text, matches, stem)`, which runs its
  steps in their order and says why once; asked `around(node)`: the innermost that holds it, by position;
  `declares(node)`.
- **`ParamTypes`** — the one type each parameter is of, by its name, and the literals that may be types in words.
- **`Specifier`** — one path an import's text names, groups spread, in `reading/imports.rs` and private to it: its
  path, whether it is rooted, whether it is of everything, and the alias the text gives it.
  `Specifier::read(text, modules)`: the keyword dropped; `a, b` two; groups spread by one recursion with their
  prefix; `a::{self}` is `a`; `a::*` is all of `a`.
- **`Selection`** — what an import selects beside its paths, as its match says, beside `Specifier`: what it picks
  out, its alias, whether it opens everything, what it leaves out.

## 2. How the smaller make the larger

```
Language
├── Definition
│   ├── Grammar
│   ├── ModuleSystem ── Anchor, Home;  Scope ── Inheritance ── Kind, Nesting, Typing;  Spelling ── Naming
│   ├── Packaging
│   └── Query ── Kind
└── Dialect ── Capture ── Kind, Shape, Role, Space

Unit
├── Declaration ── DeclarationId, Kind, Lines, Test, Signature ── Param ── WrittenType ── Span
├── Piece ── Shape, Lines
├── Links
│   ├── Reference ── Point, Name, Role, Start
│   ├── Import ── Point, Name, Binding ── Name
│   └── Include ── Point
├── LocalMap ── Space, Span;  ExportMap
└── Comment ── Lines
```

## 3. The order

| Layer | Module | Uses |
|---|---|---|
| 5 | `parser` | reading, language, unit |
| 4 | `reading` | language, definition, unit, 0 |
| 3 | `language` | definition, unit |
| 2 | `definition` | unit (`Kind`, `Shape`, `Role`, `Space`) |
| 1 | `unit` | nothing (but `position`'s places) |
| 0 | `text` | nothing (but tree-sitter's node, which `Text`, `point` and `lines` read) |

There is no circle. The unit holds no language, so a unit can be made, numbered and asked with no grammar; the
definition names the unit's kinds (what it cannot count, what a type inherits by), and the unit knows nothing of
it. A `Capture` says what `Role` a reference has and what a `Space` is, so the definition, whose query it is a word
of, sits above the unit. `Text` holds no language, for the unit's places are `position`'s and a language stands on the
unit: reading hands each step the definition with the text. The parser is above what it reads with and what it
reads into. A `Specifier` and the `Matches` are read with a module system and a dialect, for one file: they are
reading's, and the unit's `Import` holds neither.

## 4. The main flows

```
Language::new(engine, definition, load) -> Language | error:
    for grammar in definition.grammars:
        dialect = Dialect::load(engine, definition, grammar, load(grammar.module, grammar.sha256))
            -- no grammar; the query does not fit it; a capture word that is none
        dialect.covers(definition)
            -- a kind or shape neither captured nor lacked, or both; a lacked word no kind or shape
        -- either refused by the language's name and the grammar's module

Parser::read(language, name, text) -> Unit | error:
    dialect = language.dialect(extension of name)             -- none: another language
    tree    = parse(text)                                     -- none: given up
    reading::read(language.definition, dialect, tree, text, name without its extension)

reading::read:
    matches = Matches::of(dialect, tree, text)               -- what an @not takes back is gone
    declarations = Declarations::read(definition, text, matches, stem):
        regions = Region::all(matches, Kind)
        declare: the file (bare, all lines, all bytes), then one for each region, its parent, its
            name (marks and generic arguments left out; a field without one by its place among its siblings), its
            Lines, its lead its first line, what its match captured as @type as what it returns
        describe: for (match, capture, node) in matches.said(), each said once of a declaration and of a node
            (of a parameter, of its name: `a, b int` are two): the declaration is the match's @of, else for an
            annotation the one test::written_on finds, else the one around it; an annotation moves its lead up
            to its line; then
            attributes, returns, implements and derives, parameters (with their WrittenType and ParamTypes' `of`),
            owner, public, private, test
        join_clauses, where the syntax says functions are written in clauses
        lead_with_comments: up through the comments right above, each on lines of its own, ending on the line before
        read_owners: an owner not said is the type or impl around it
        count_tests: what is in test code is test code; its lines are taken from all around
        read_makes: each @returns.of names what the declaration around it makes
    test_code = test::test_code(matches, declarations.declares)
    pieces: Region::all(matches, Shape); an arm is right under its branch; the declaration around each; text
        of a call (what is called, before its arguments, unrooted, spaces only between words), a literal or a
        comment (trimmed); whether an attribute holds it
    links:
        references: the paths in each @tokens (runs of names the member joint joins, two or more: types), and
            matches.references() (the widest of each syntax, no part of a wider one) but names being given and
            what is in an import; each starts Outside inside an @implements, else at the Receiver inside an @given
            where it is no type, else Inside; its text is the call's or with its @rest, its arity, generic
            arguments and spaces left out, unrooted; sorted by byte
        imports: for each @import, Specifier::read of its text; those aliased with the word for nothing are left
            out, and give `but`; each binds Everything(but) where it is of everything or the match @open, else
            its alias, the text's alias or what it picks out, else by Naming: its last part, Declared, or Root
            (its first part); test code where test_code holds it
        includes
    locals: each @local / @local.type, of the declaration around it, holding where its @locals statement
        says (from the end of @locals.since to the end of @locals.until), else everywhere
    exports; namespaces (each in the one before where Home is Nothing, else only the first; `reading::namespaces`);
        test modules (those test_code holds)
    comments: each @comment, trimmed, without the closing; beside code it is about its line, else from it to the
        end of the next sibling that is no attribute of the same declaration (`text::lines`), else its own line
    error: the line of the first and innermost node that did not parse; where all did, of the first @broken
        that no @_x knows

Graph::from(code):  unit.after(nodes so far) for each file (Renumber), and its declarations are the next nodes
Declaration::size:  its lines but its test lines
```

## 5. Where the cases differ

- **Languages** share all the code; each is a definition file, its grammars, and its program in
  `domain/indexing/crates/graph/tests/programs/<language>/`, beside the one test that reads it. One more is one more
  definition and one more program, and nothing else changes.
- **Grammars of a language** are `Dialect`s: all share the language's query; each adds its own, read after it.
- **Kinds and shapes** are cases of `Kind` and `Shape`, each with its word. One more is one case and its word;
  every definition must then capture it or say it lacks it: that is the price of exact.
- **Captures** are cases of `Capture`, read from one table; one more is one case, one line of `WORDS`, and what it
  fills in `reading`.
- **Anchor, Home, Inheritance, Nesting, Naming, Binding, Role, Start, Space, Test** are closed sums: each case
  holds what it needs. One more is one case where its word is read.

For unqualified calls, `@reference.method` separates methods from fields and local variables.
`@arguments` gives the value argument count. `@import.static` selects static members, and
`@method.static` and `@method.variadic` describe eligible methods.
A private `@import.local` stays within its module and descendants. `@import.scope` names the
ancestor where a restricted import becomes visible.

Decided where the requirements leave it: the definition is TOML; a declaration not said public is not, and of
`@public` and `@private` the last counts; `@of` names the declaration a match's captures are said of; `@rest`
carries a declaration's lines to its end; `@type` is a field's type as `@returns` is a function's; `@alias`, `@open`
and `@but` give an import what its text does not; `@arguments` counts a reference's arity; `@passed` is re-exported
(who imports the file has it too), `@shared` is package-wide (every file of the package has it); every branch of `#if … #endif` is read because the grammar
keeps them all, which is why a grammar update is judged by it; the programs are checked by graph's tests, which load
their grammars as a user does; one syntax captured as two roles, as wide, is one reference of the first `Role` (a
value before a type), as the code always answered.

Where the code departs from what was designed first, and why:

- A name written in code is a `Name` of its text, with what an import picks out and whether it is rooted, not of
  `roots` and `parts`: graph looks a name up by its text. Module addresses and digests are text: the loader, not
  lang, fetches a module and checks its digest. There is no `Arity`: an arity is a number, or none where the
  language does not tell.
- The definition's types are its file's tables (`ModuleSystem` holds what a `PathSyntax` would, `Spelling` an
  `ImportSyntax`, `Query` a `Coverage`; the layout is the definition's own fields), for that file's form is its
  writers'. The file's `imports` is the field `modules`, for `imports` are a file's own imports here; its `names`
  is `Spelling`, for `Links` holds what a file names; `here`, `anywhere`, `around`, `inherited` and `inside` are no
  nouns, and are `home`, `Home::Nothing`, `nesting`, `inheritance` and `Naming::Declared`. `Typing` keeps its name:
  `Types` would read as a list of types. `roots` and `default` are the file's nouns, and the code's.
- `Kind` and `Shape` are the unit's, beside what has them, so the definition, which names kinds, stands on the unit.
  The spec allows one directory below `src/`, so a part is in the file of what holds it, not in a directory of its
  owner, and is read through that file's module: `unit::declaration::Kind`, `unit::piece::Shape`,
  `definition::modules::Home`. `DeclarationId` is beside the `Declaration` and given at the root with it: every user
  knows a declaration by it, and its name says whose it is.
- `Specifier` and `Matches` are reading's: each is of one file being read, and only reading asks them.
- Errors are `anyhow` errors with what went wrong in words: whoever loads or reads only shows them.
- A `Parser` is kept for many files: a dialect that parses would load its grammar for each.
- An `Import` is one for each path written. `import a.b` binds `Root(a)`, not a second import of `a`, which would be
  a name more to look up. What an import picks out is its name's `member`, as the `Name` above says: graph takes
  an import's name and its root alike, member and all; everything is a case of `Binding`. Its `passed` and `shared`
  are the query's words.
- What a file names, imports and includes is its `Links`, what it links to before it is looked up, which graph's
  linking resolves: `Names` read as a list of `Name`s, and `Mentions` would be graph's `Mention`, a name whose
  target is not known. `Name` is the unit's (`lang::unit::Name`): at the root it read as a language's name. `Signature::makes` keeps its name too: graph, host and the rules' interface call
  the type a function makes so, and `Typing::makes` asks whether a method named as its type makes it, the same verb.
- A name in code with a receiver has `Start::Receiver`, not "a member, else a value": graph takes what it names for
  unknown, as it did.
- `@not` takes back what was claimed of a node before it, of a meaning and of what is said alike, once, in
  `Matches::of`.
- What an annotation is written on is found once, by `test::written_on`: the declarations look it up in what they
  declare, and test code is the `Spans` of it, which reach what is no declaration too (an import, a module in a file
  of its own). "Mark" has one meaning in the code, the punctuation a name is written between (the file's `marks`);
  what stands before a declaration is an annotation.
- The places in a file's text are `position`'s, not the root's: a span or a line is of a text, not of a language.
  `Text` is a file's text alone, with no language, for the module would otherwise stand on the language, which
  stands on the unit: reading hands the steps the definition beside it, and the marks a name
  is written between are taken off by the `Query` that says them.
- A `Comment` is a part of the unit, given at the root with the unit's other entities; the `linter:allow` syntax is
  the host's judge's, which alone lets findings off. `Capture` is the query's, in `definition/capture.rs`, and the
  language's `Dialect` reads its words.
- `Test` has two cases, all of it and so many lines: nothing tells an annotated declaration from one in test code.
- What a declaration extends and what an attribute derives are one list, `implements`, in the order written: the
  first is what a class inherits from.
- A `Signature` holds what a declaration says beside its name, for a struct holds nine fields at most; its attributes
  are the declaration's.
- `Kind::is_type` is a type that can have members, which an `impl` is not: an `impl` is of a type.
- `Unit` holds what its file links to (`Links`), what it gives (`LocalMap`, `ExportMap`), where it is and its test
  modules, apart; graph keeps each by file: there are no `Units`. A program is no type: the programs are files, and
  graph's tests read them, for loading a grammar is the loader's, above lang.
