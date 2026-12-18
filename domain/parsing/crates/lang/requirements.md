# Reading a language: requirements

Reads source files of any language that has a definition, and says of each the same things in the same words:
what it declares, what code is in it, what it names and imports, what types it writes, what its comments let off,
and where it did not parse. It hands on what the definition says to those that find files, packages and meanings.

## What it is given

- **A language's definition**, as text. It says:
  - its name; its family, whose languages import each other's files (its own name if not said); its grammars, each
    a module by address or by path from the definition, with the digest of its bytes, the extensions it reads, and
    query text of its own beside the language's (`.tsx` beside `.ts`);
  - what marks a directory of installed or built code (a name, or after `/` a file put in it; `[]` where nothing
    does); the files that are tests where nobody says which, as globs from their package; name endings that only
    say what is in another file (`wallet.d.ts` is `wallet` where nothing else is);
  - its packages, if any say so: the manifest's file name (`*` is any text), the workspace's, the files that name
    files of the project (in a list one stands for another; an earlier list comes first), the module that reads
    them and its digest, and the library that comes with the language: `std`;
  - how imports become files: what joins a path (`::`); what a path may start with, and whether that is the
    package's source, here, or the one above; what here is (the namespace a file declares, the file's own module,
    its directory, or nothing: no file is a module); which file names stand for their directory (`*` every one);
    whether a name in a module may be a module (`from . import models`); whether what a file imports can be
    imported from it; what a path may end in and still be the module (`./wallet.js`); from which types it extends
    a type has names (none, each, or a class the first and a struct none); what module `a.b` has of `a`; whether
    importing everything hides what is beside the file; whether a type may be written in parts; whether
    `Wallet<T>` is another than `Wallet`; whether a method called as its type makes it; whether a name may mean
    the type of what is called so;
  - how an import's text gives names: what joins a name to what is in it (the path's joint if not said), the
    keyword it starts with (`import `), what comes before an alias (` as `), the marks that open, part and close a
    group (`{ , }`), the words for everything (`*`; as an alias, nothing: `_`), what opens a generic's arguments
    (`<`), the word for the module itself (`self`), what an import without an alias is called (its last part, its
    first, or what the imported file says it is), and what a file's one export without a name is known as;
  - a query: patterns over the grammar's syntax, whose captures say what it means. A kind (`@module`, `@class`,
    `@struct`, `@union`, `@interface`, `@trait`, `@impl`, `@enum`, `@enum-member`, `@type-alias`, `@function`,
    `@method`, `@field`, `@constant`, `@variable`, `@macro`) or a shape (`@branch`, `@arm`, `@match`, `@loop`,
    `@closure`, `@call`, `@return`, `@literal`, `@comment`); of a declaration `@name`, `@type`, `@public`,
    `@private`, `@attribute`, `@derives`, `@implements`, `@returns`, `@returns.of`, `@param`, `@param.of`,
    `@owner`, `@test`, `@of`, `@rest`, `@not`; of names `@reference` (`.type`, `.member`, `.near`), `@arguments`,
    `@local`, `@local.type`, `@locals` (`.since`, `.until`), `@given`, `@tokens`, `@namespace`; of imports and
    exports `@import`, `@alias`, `@open`, `@shared`, `@but`, `@passed`, `@nameless`, `@export`, `@import.file`,
    `@test.module`; `@broken`; and `@_x`, only for the query's own tests. Beside it: the kinds and shapes it has no
    syntax for; the kinds it cannot see all of (a field may be whatever a method gives the object); whether a
    function may be written in clauses; the marks a name may stand between (`:` of `total: 0`); what closes a
    comment (`*/`).
- **The bytes of each module**, by address and digest, from who loads the language: it fetches nothing. And the one
  runtime all modules run in.
- **A file**: its name, extension included, and its text.

## What it gives back

- Of a definition, no grammar loaded: all it says; for people, the files it reads, where its packages are read from
  or that nothing says, its library, and what it has no syntax for or cannot count, so a rule asking that is
  refused; whether it reads a path, by its last extension; whether it lacks a kind or shape; whether a module has
  what is in the directory of its name (`models.rs`, `models/`); whether every file stands for its directory. Of a
  loaded language, the same, whether it reads an extension, and whether it tells every one of a kind.
- From how imports are read: what joins a name to a member; `Wallet<T>` without its arguments, and how many it has;
  a path in parts, its roots first; a path without its root, and whether it had one; which of the types a type
  extends it has names from.
- Of a file:
  - its declarations, in the order they start, the file first: kind, name, lines, the line it starts on with the
    comments and attributes right above it, the one it is in, whether it can be named from outside, whether it is
    test code and how many of its lines are, its parameters (name or pattern, and type as written), what it returns
    or a field's type, the type it is a member of, what it is by declaring it (a trait, a class it extends), and its
    attributes. Of `pub fn save(&self, conn: &Conn, count: u32) -> u32` the parameters are `conn: &Conn` and
    `count: u32`, and it returns `u32`;
  - its code, in the order it starts: each piece of a shape, with the piece it is in, the declaration it is in, its
    lines, whether an attribute says it, and its text;
  - what it names, in source order: the declaration it is in, line and first byte, the path and whether it is from
    the root, what it is looked for as (a value, a type, a member of the type around it, or that or else a value),
    where it is looked up from, and of how many arguments it is; and each import, with what it picks out of the
    module, whether it is of everything, and whether it is test code;
  - the names its imports give: by the declaration that imports, the name (or that it is the one the imported file
    says, or everything), the path, what is left out, whether who imports the file has them too, and whether every
    file of the package does;
  - the names a declaration gives of its own, as a value or a type, and the bytes where each holds; what it exports
    by another name or none; the files it names by path, and where; its modules in files of their own that are test
    code; its namespace, and each it is in, the outermost first;
  - the one type a parameter or a return is of (`&Wallet`, not `Vec<Wallet>`), and where a parameter's type is;
  - what its comments let off: the rules, why, and the lines or the whole file; the first line that did not parse.
- A declaration from a kind, name and lines alone: a manifest is one. What a file says, renumbered, so that many
  files are one list. A declaration's size: its lines but those of test code. Whether a let-off holds for a finding.

## Rules

- A definition is refused when it is not one. A language is refused, by its name and module, when a module is no
  grammar, a query does not fit it, a capture is no word above and does not start with `_`, a kind (but the file)
  or shape is neither captured nor said to be missing, or both, or what is said missing is no kind or shape.
- A file is read by the grammar of its extension; one of no grammar of the language is refused, and so is a parse
  given up. One loaded language serves readers on many threads at once.
- Each language comes with one program, read as in every other: nothing broken; `save` a public method of `Wallet`
  (a function where there are none) taking `conn` and `count`; `total` of `Wallet`; each `hide` private; `LIMIT` a
  constant or variable; in `save` a branch that returns with two arms that call, a loop, a match of two arms that
  call, a closure that calls, and a call, less what the language has no syntax for.
- Where patterns declare one syntax differently, the last in the query counts; `@not` takes back what one before it
  said. A syntax is one declaration per end, in the innermost that holds it; the file holds all. What is taken
  apart is declared: each of `export const { size, rest } = …` is a public constant.
- A name is as written, without marks, spaces or generic arguments: `Wallet<T>` is `Wallet`. A field without one is
  called by its place from 0: `Pair(u32, u32)` has `0` and `1`. A file is its name without the last extension.
  Lines run to the end of what continues a declaration; what ends with a line's break ends on that line.
- Where functions are written in clauses, those right after one another in one declaration, of one kind, name and
  number of parameters, are one: to the last one's end, with all their attributes and the first one's parameters.
- What is said of a declaration is said once, though several patterns say it, and of the one the query names, else
  of the one around it. An attribute, a derive or a test mark is of the declaration right after it, attributes
  between left out, or of the one it ends; where other syntax follows, of nothing. A member is of the type it is
  written for (`impl Wallet`), else of the type around it. The comments right above a declaration are its own: each
  on lines of its own, the last on the line before it or its attributes, the others each on the line before the
  next.
- `a, b int` are two parameters; what a parameter that is a function takes, the function around it does not.
- A test is known by its mark: `@Test`, `[Theory]`, but not `@Testing` or `[Obsolete]`. What is marked is test code
  with all it holds, and its lines are taken from the size of all around it.
- An arm is right under its branch, though the language puts an `else if` inside the `else`. A call's text is what
  is called, without arguments or root, words kept apart: `new Wallet`, `Wallet::open`. A literal or comment is
  trimmed; others have no text. Every branch of `#if A … #elif B … #else … #endif` is read.
- `Wallet.open()` names `Wallet.open`; `Wallet<K, List<V>>` names `Wallet`, of two arguments where the language
  tells them apart; `::a` is from the root, but not where a file is its directory. Of a syntax that patterns see
  less and more of, the most counts; of `a::b::c`, captured in parts, only the whole. A name being given, and one
  in an import, name nothing. In a macro's tokens only paths are names, as types: `Wallet::new`.
- A name in what a type extends is looked up from outside the type; a value in code that is given something (a
  lambda with a receiver) may be a member of that first; any other from where it is.
- A local holds in all the declaration it is in, but where the query says when it starts: the `view` of
  `let view = view();` holds only after `view()`, which is the function.
- An import is read from its text: the keyword left out, `import a, b` is two, groups spread
  (`crate::{api::State, models::{self, wallet::{Id as W, db}}}` is `crate::api::State`, `crate::models`,
  `crate::models::wallet::Id` as `W`, and `crate::models::wallet::db`), `a::*` is all of `a`, and
  `a.{b => _, _}` all of `a` but `b`. It gives its alias, else what it picks out, else as the language says:
  `import a.b` gives `b`, or `a` (and then imports `a`), or what the imported file says it is.
- A namespace inside another is both, where a name is one in all files; elsewhere the first is the file's.
- A let-off is a comment whose first line starts, after its marks, `linter:allow`, then rules apart by commas or
  spaces, then `--` and why; its closing is no part of it. `linter:allow-file` is the whole file. Else it is its
  own line when code is before it there, or from it to the end of what follows it, attributes left out; with
  nothing after it, its own line. One of the whole file holds for every finding; another for one on its lines.
- What did not parse is told by its first and innermost line; where all parsed, by the first that the grammar took
  for something it is not and no pattern knows. Where a parameter's type has text in it, it may be a type in words
  (`"Wallet"`): where it is is not given.

## What is not required

Nothing it gives back goes unused. Its users never ask it to fetch a module, to choose which files are read or are
tests, or which declaration a name, a type or an owner means, or which file a declaration is in: it gives each as
written, and the design leaves the rest out.
