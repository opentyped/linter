# Reading a language: concepts

A **definition** says how a language is written. Loaded with its grammars, it is a **language**. A `Parser` reads a
file of a language into a **unit**: what one file says, in words that are the same for every language. Everything
that differs between languages is in the definition, as data. No language is code.

## 1. The concepts

Lines are counted from 1, bytes from 0. "Gives" means "returns", "or none" means an `Option`, and every list keeps
source order.

### Primitives (values, layer 0, one file each at the crate's root)

| Name | What it is | Holds | Asked |
|---|---|---|---|
| `Point` | a place in a text | line, byte | made `from` a syntax node: where it starts |
| `Span` | a run of bytes | start, end | `holds(byte)`, `contains(span)`; `ALL` |
| `Lines` | a run of whole lines | first, last | `one(line)`, `count()`, `holds(line)`; of a node to the end of another: what ends with a line's break ends on that line |
| `Path` | a path as written | its text, what an import picks out of where it leads (or none), whether it is from the root | — |
| `Kind` | what a declaration is: `File`, `Module`, `Class`, `Struct`, `Union`, `Interface`, `Trait`, `Impl`, `Enum`, `EnumMember`, `TypeAlias`, `Function`, `Method`, `Field`, `Constant`, `Variable`, `Macro` | — | its word (`<&str>::from`, `parse`), every one (`VARIANTS`), `is_type()`: `Class` to `Enum` but `Impl` |
| `Shape` | what a piece of code is: `Branch`, `Arm`, `Match`, `Loop`, `Closure`, `Call`, `Return`, `Literal`, `Comment` | — | its word, every one |

A name, an extension, a glob, a rule, a module's address and its digest are text: nothing is asked of them here
but their text.

### Let-offs (module `suppression`, layer 1)

- **`Suppression`** — a comment that lets findings off. Holds the line it is on, its rules, why (the text after `--`,
  empty where none) and a **`Reach`**: `File` or `Lines(lines)`. `Suppression::read(comment, closing, line, lines)`
  or none: after its marks the first line starts `linter:allow` (it reaches what `lines` gives, asked only then) or
  `linter:allow-file` (it reaches `File`), then rules parted by commas or spaces; the closing is no part of it.
  Asked `reaches(line)`: its reach is `File`, or holds the line; what is on no line is the file's.

### The definition (module `definition`, layer 2)

The definition's types are the tables of its file, for that file is written by people, and specs name such files:
its form is theirs, and a type is one table.

- **`Definition`** — a language's definition file (TOML), read whole with `parse()` (`FromStr`), with no grammar
  loaded. Holds a name, the name endings that only say what is in another file (`aside`), a family, the
  `Grammar`s, what marks a directory of installed code, the globs of test files, the `ModuleSystem` (its table
  `imports`), its `Packaging` or none, and its `Query`. Asked `family()` (its name where none is said),
  `reads(path)` (by its last extension), `lacks(word)`, `tells(kind)`, `joins()` (a file has the directory of its
  name), `shares()` (every file stands for its directory). Shown with `{}` (`Display`): what it is for who writes a
  spec, from its grammars, its `Packaging` and its `Query`.
- **`Grammar`** — one grammar: its module's address, its digest, the extensions it reads, and query text of its own.
- **`ModuleSystem`** — how imports become files, and how paths are written: the joint (`separator`), the root words
  and the **`Root`** each is (`Package`, `Here`, `Parent`), **`Here`** (`Namespace`, `Module`, `Directory`, or
  `Nothing`, written `anywhere`: no file is a module), the file names that stand for their directory, whether a name
  in a module may be a module, whether what a file imports can be imported from it, the endings a path may have and
  still be the module, its **`Scope`** and its **`Naming`**. Asked `member()` (the member joint), `plain(name)`
  (without generic arguments), `arity(name)` (how many, where the language tells them apart), `split(path, joint)`
  (roots first), `unrooted(path)` (without a leading joint, and whether it had one; not where every file is its
  directory).
- **`Scope`** — what a name may be besides what is imported by it: its **`Inheritance`** (`Nothing`, `All`,
  `First`: a class the first, a struct none; asked `of(kind, supers)`), what module `a.b` has of `a` (**`Outer`**:
  `Said`, `Nothing`, `All`), whether importing everything hides what is beside the file, whether a type may be
  written in parts, and **`Typing`**: whether `Wallet<T>` is another than `Wallet`, a method called as its type
  makes it, a name may mean the type of what is called so.
- **`Naming`** — how an import's text gives names: the member joint, keyword, alias words, group marks, the words for
  everything (as an alias, for nothing), the generic opener, the word for the module itself, the **`Bare`** rule
  (`Last`, `First`, `Inside`: what the imported file says), and the name of a file's nameless export.
- **`Packaging`** — how a language's packages are written down: manifest, workspace, the lists of files that name
  files of the project, the reader module and its digest, and its `library`. Handed on; shown with `{}`.
- **`Query`** — the patterns and what is said beside them: the kinds and shapes it has no syntax for (`without`),
  the kinds it cannot see all of (`partial`), whether functions are written in clauses, the marks a name may stand
  between, what closes a comment. Shown with `{}`: what a rule cannot ask of it.

### Specifiers (module `specifier`, layer 3)

- **`Specifier`** — one path an import's text names, groups spread: its path, whether it is rooted, whether it is of
  everything, and the alias the text gives it. `Specifier::read(text, modules)`: the keyword dropped; `a, b` two;
  groups spread with their prefix; `a::{self}` is `a`; `a::*` is all of `a`.

### The unit (module `unit`, layer 3)

A declaration is known by its **`DeclarationId`**: its place among its file's, the file `FILE`, 0. Nothing here
knows a language, and the unit and the definition know nothing of each other.

- **`Declaration`** — one thing a file declares; the file is the first. Holds its parent (none for the file), kind,
  name, `Lines`, `lead` (the line it starts on with the comments and attributes right above it; its first where
  there are none), whether it can be named from outside, its **`Test`** (`All`: it is marked, or in what is;
  `Lines(n)`: so many of its lines are), its `Signature`, its attributes. Asked `is_test()`, `size()` (its lines but
  its test lines). `Declaration::bare(kind, name, lines)` is one with nothing else, as a manifest.
- **`Signature`** — what a declaration says beside its name, as written: its `Param`s, what it returns or its
  field's type, the one type that is by its name (`makes`), its owner, and what it is by declaring it
  (`implements`: what it extends and what an attribute derives, in the order written).
- **`Param`** — one name a function takes: a name or pattern, its **`WrittenType`** or none (its text, and its `Span`
  where it has no text in it: else it may be a type in words), and the one type it is of by its name (`of`: of
  `&Wallet`, `Wallet`; of `Vec<Wallet>`, none).
- **`Piece`** — one piece of code: shape, the piece around it (by its place among its file's), the declaration it is
  in, `Lines`, whether an attribute says it, its text (empty but of a call, a literal or a comment).
- **`Reference`** — a name code uses: its declaration, `Point`, `Path`, **`Sought`** (`Value`, `Type`, `Member`,
  `Near`: a member, else a value), where looking it up **`Start`**s (`Inside` the declaration, in something `Given`
  there, `Outside` it in what it extends), and its arity or none.
- **`Import`** — one path an import names: its declaration, `Point`, `Path` (with what it picks out), what it
  **`Given`**s (`Name(name)`; `Root(path)`: `import a.b` gives the module `a`; `Declared`: by the name the imported
  file says; `Everything(but)`), whether it is test code, whether who imports the file has it too (`passed`), whether
  every file of the package has it (`shared`). Asked `name()`, `bound()` (what the name it gives names), `but()`.
- **`Include`** — a file named by its path: the declaration, its `Point`, the path as written.
- **`LocalMap`** — the names declarations give of their own (by declaration, **`Space`** `Value` or `Type`, and
  name), each with the `Span`s where it holds. Asked `holds(declaration, space, name, byte)`, `names()`.
- **`ExportMap`** — what a file calls itself what it exports as another name, or as none. Asked `get(name)`.
- **`Names`** — what a file names and the names it gives: its `Reference`s, its `Import`s (as the query captures
  them), its `LocalMap`, its `ExportMap`, its `Include`s, its test modules by name, its namespaces (each whole,
  outermost first). Asked `namespace()`: the innermost.
- **`Unit`** — what one file says: its `Declaration`s, its `Piece`s, its `Names`, its `Suppression`s, and the first
  line that did not parse, or none.
- **`Numbered`** — what holds numbers of a file's declarations: `after(first)` gives the same, each moved by `first`.
  A `DeclarationId`, each kind that holds one, `Option`s and `Vec`s of them, `LocalMap`, `Names` and the `Unit` are.
  A piece's parent is no declaration, and stays.

### The language (module `language`, layer 4)

- **`Language`** — a definition with its grammars loaded. Holds the `Definition` and a `Dialect` for each grammar.
  `Language::new(engine, definition, load)` loads each grammar's module from what `load` gives for its address and
  digest; asked `speaks(extension)`.
- **`Dialect`** — one grammar loaded with the language's query and its own after it, so its own patterns come last
  and count: `.tsx` is a dialect of the language of `.ts`. Holds the extensions it reads, the grammar, the compiled
  query, and the `Capture` of each capture word. Asked `reads(extension)`, `covers(definition)`: every kind but the
  file and every shape is captured or lacked, not both, and what is lacked is a kind or shape.
- **`Capture`** — one word of the query's closed vocabulary: `Kind(k)`, `Shape(s)`, `Local(space)`,
  `Reference(sought)`, one case for each other word, and `Own` for words starting `_`. Read with `parse()`; asked
  `says()` (said of a declaration), `marks()` (an attribute, a derive, a test mark: of what it stands before).
- **`Match`** — what one pattern matched: its captures. Asked `get(capture)` (the first), `has`, `last(node)` (the
  node, or the `@rest` after it that ends last), `bytes(node)`.
- **`Matches`** — every match of a dialect's query in a tree, in query order. Asked `captured(capture)` (each match's
  first), `captures()` (every one), `ids(capture)`, `said()` (what is said of declarations in the order written: what
  `@not` takes back, and the parameters of a parameter, left out), `references()` (each captured reference, of one
  syntax the widest), `spans(capture)`.

### Reading (module `reading`, layer 5) and the parser (layer 6)

- **`Parser`** — one tree-sitter parser with its WASM store, kept by who reads many files on one thread, for a grammar
  takes longer to load into it than most files to read. `read(language, name, text) -> Unit`, or why not: no grammar
  of its extension, or the parse given up.
- `reading::read(language, dialect, tree, text, stem) -> Unit`: the one verb of the module, its steps below.
- **`Source`** — a file's text in its language: the text of a node, on one line, without the marks around a name,
  what a call calls, whether a node starts its line, all its lines. Beside it: a node's line, its named siblings but
  extras, and what a mark stands before.
- **`Nested`** — the syntax the query gives one meaning (a kind, or a shape), in the order it starts, each under the
  innermost that holds it: of one node to one end, the last pattern's claim, unless an `@not` took it back.
- **`Declarations`** — the declarations while they are read, each with the `Span` it is on. Asked `around(node)`: the
  innermost that holds it, by position.
- **`ParamTypes`** — the one type each parameter is of, by its name, and the literals that may be types in words.
- **`Tested`** — the spans of what is marked as test code: what a test mark is said `@of`, else what it stands before.
- **`Selection`** — what an import selects beside its paths, as its match says: what it picks out, its alias,
  whether it opens everything, what it leaves out.

## 2. How the smaller make the larger

```
Language
├── Definition
│   ├── Grammar
│   ├── ModuleSystem ── Root, Here;  Scope ── Inheritance ── Kind, Outer, Typing;  Naming ── Bare
│   ├── Packaging
│   └── Query ── Kind
└── Dialect ── Capture ── Kind, Shape, Sought, Space;  Matches ── Match

Unit
├── Declaration ── DeclarationId, Kind, Lines, Test, Signature ── Param ── WrittenType ── Span
├── Piece ── Shape, Lines
├── Names
│   ├── Reference ── Point, Path, Sought, Start
│   ├── Import ── Point, Path, Given
│   ├── LocalMap ── Space, Span;  ExportMap
│   └── Include ── Point
└── Suppression ── Reach ── Lines
```

## 3. The order

| Layer | Module | Uses |
|---|---|---|
| 6 | `parser` | reading, language, unit |
| 5 | `reading` | language, specifier, definition, unit, suppression, 0 |
| 4 | `language` | definition, unit, 0 |
| 3 | `specifier` · `unit` | definition · suppression, 0 — and not each other |
| 2 | `definition` | 0 |
| 1 | `suppression` | 0 |
| 0 | the primitives, one file each at the crate's root | nothing (but tree-sitter's node, which `Point` and `Lines` are made from) |

There is no circle. The unit holds no language, so a unit can be made, numbered and asked with no grammar. A
`Capture` says what is `Sought` and what a `Space` is, so the language sits above the unit. The parser is above
what it reads with and what it reads into. A `Specifier` is read with a module system: it is above the definition,
and the unit's `Import` does not hold one.

## 4. The main flows

```
Language::new(engine, definition, load) -> Language | error:
    for grammar in definition.grammars:
        dialect = Dialect::load(engine, definition, grammar, load(grammar.module, grammar.sha256))
            -- no grammar; the query does not fit it; a capture word that is none
        dialect.covers(definition)
            -- a kind or shape neither captured nor lacked, or both; a lacked word no kind or shape

Parser::read(language, name, text) -> Unit | error:
    dialect = language.dialect(extension of name)             -- none: another language
    tree    = parse(text)                                     -- none: given up
    reading::read(language, dialect, tree, text, name without its extension)

reading::read:
    matches = Matches::of(dialect, tree, text)
    declarations:
        nested = Nested::all(matches, Kind)
        Declarations::declare: the file (bare, all lines, all bytes), then one for each nested, its parent, its
            name (marks and generic arguments left out; a field without one by its place among its siblings), its
            Lines, its lead its first line, what its match captured as @type as what it returns
        describe: for (match, capture, node) in matches.said(), each said once of a declaration and of a node
            (of a parameter, of its name: `a, b int` are two): the declaration is the match's @of, else for a mark
            the one it stands before or is the first part of, else the one around it; a mark moves its lead up to
            its line; then attributes, returns, implements and derives, parameters (with their WrittenType and
            ParamTypes' `of`), owner, public, private, test
        join_clauses, where the query says functions are written in clauses
        lead: up through the comments right above, each on lines of its own, ending on the line before
        own: an owner not said is the type or impl around it
        count_tests: what is in test code is test code; its lines are taken from all around
        make: each @returns.of names what the declaration around it makes
    tested = Tested::of(matches)
    pieces: Nested::all(matches, Shape); an arm is right under its branch; the declaration around each; text
        of a call (what is called, before its arguments, unrooted, spaces only between words), a literal or a
        comment (trimmed); whether it is inside an attribute
    names:
        references: the paths in each @tokens (runs of names the member joint joins, two or more: types), and
            matches.references() but names being given, parts of a wider one captured, and what is in an
            import; each is Start::Outside inside an @implements, else Inside for a type, Given inside an
            @given, else Inside; its text is the call's or with its @rest, its arity, generic arguments and
            spaces left out, unrooted; sorted by byte
        imports: for each @import, Specifier::read of its text; those aliased with the word for nothing are left
            out, and give `but`; each gives Everything(but) where it is of everything or the match @open, else
            its alias, the text's alias or what it picks out, else by Bare: its last part, Declared, or Root
            (its first part)
        locals: each @local / @local.type, of the declaration around it, holding where its @locals statement
            says (from the end of @locals.since to the end of @locals.until), else everywhere
        exports, includes, test modules (those that are marked as test code), namespaces (each in the one
            before where Here is Nothing, else only the first)
    suppressions: each comment that is a let-off; beside code it reaches its line, else from it to the end of
        the next sibling that is no attribute of the same declaration, else its own line
    broken: the line of the first and innermost node that did not parse; where all did, of the first @broken
        that no @_x knows

Graph::from(code):  unit.after(nodes so far) for each file, and its declarations are the next nodes
Declaration::size:  its lines but its test lines
```

## 5. Where the cases differ

- **Languages** share all the code; each is a definition file, its grammars, and its program in `tests/<language>/`.
  One more is one more definition and one more program, and nothing else changes.
- **Grammars of a language** are `Dialect`s: all share the language's query; each adds its own, read after it.
- **Kinds and shapes** are cases of `Kind` and `Shape`, each with its word. One more is one case and its word;
  every definition must then capture it or say it lacks it: that is the price of exact.
- **Captures** are cases of `Capture`, read in one place; one more is one case and what it fills in `reading`.
- **Root, Here, Inheritance, Outer, Bare, Given, Sought, Start, Space, Reach, Test** are closed sums: each case holds
  what it needs. One more is one case where its word is read.

Decided where the requirements leave it: the definition is TOML; an unmarked declaration is not public, and of
`@public` and `@private` the last counts; `@of` names the declaration a match's captures are said of; `@rest`
carries a declaration's lines to its end; `@type` is a field's type as `@returns` is a function's; `@alias`, `@open`
and `@but` give an import what its text does not; `@arguments` counts a reference's arity; `@shared` is
re-exported, `@passed` is package-wide; a whole-file suppression holds for every finding of its rules; every branch
of `#if … #endif` is read because the grammar keeps them all, which is why a grammar update is judged by it; the
programs are checked by graph's tests, which load their grammars as a user does.

Where the code departs from what was designed first, and why:

- Paths, names and module addresses are text, not `Path { roots, parts }`, `Name`, `Address` and `Digest`: graph looks
  a path up by its text, with what an import picks out of it, and the loader, not lang, fetches a module and checks
  its digest. There is no `Arity`: an arity is a number, or none where the language does not tell.
- The definition's types are its file's tables (`ModuleSystem` holds what a `PathSyntax` would, `Naming` an
  `ImportSyntax`, `Query` a `Coverage`; the layout is the definition's own fields), for that file's form is its
  writers'.
- Errors are `anyhow` errors with what went wrong in words: whoever loads or reads only shows them.
- A `Parser` is kept for many files: a dialect that parses would load its grammar for each.
- An `Import` is one for each path written. `import a.b` gives `Root(a)`, not a second import of `a`, which would be
  a name more to look up. What an import picks out is its path's `member`; everything is a case of `Given`.
- A name in code that is given something has `Start::Given`, not "a member, else a value": graph takes what it names
  for unknown, as it did.
- `Test` has two cases, all of it and so many lines: nothing tells a marked declaration from one in test code.
- What a declaration extends and what an attribute derives are one list, `implements`, in the order written: the
  first is what a class inherits from.
- A `Signature` holds what a declaration says beside its name, for a struct holds nine fields at most; its attributes
  are the declaration's.
- `Kind::is_type` is a type that can have members, which an `impl` is not: an `impl` is of a type.
- `Unit` holds its `Names`, and graph keeps them by file: there are no `Units`. A program is no type: the programs are
  files, and graph's tests read them, for loading a grammar is the loader's, above lang.
