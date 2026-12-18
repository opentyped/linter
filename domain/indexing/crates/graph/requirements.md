# Requirements: the linked code of a project

It takes a project as it was read, file by file, and says what each name written in its code means: which
declaration, in which file, or which package from outside. It gives back the project with those links, and what
search and the page are made of.

## What it is given

- **The files**, sorted by path, each with its path, its language or none, whether all of it is test code, and what
  reading it found:
  - its declarations, the file itself first, each in the one it is written in: kind, name, lines, whether it can be
    named from outside, whether it is test code, and how it is declared: parameters with their types as written,
    what it returns or a field's type, the type it is a member of wherever it is written (`func (w *Wallet) Save`),
    what it extends or implements as written, its attributes;
  - its code in pieces (calls, branches, arms, loops, comments, literals), what its comments let off, and the line
    of the first part that did not parse;
  - every name it writes: in which declaration, line and byte, the path as written with the member an import picks
    and whether it is from the root, what is wanted there (a value, a type, a member of the type around it, either
    of those, or the path of an import), whether it imports everything, whether it is test code, whether it is
    meant from outside its declaration (what a class extends) or inside something given whose members come first
    (Kotlin's `with(x) { note() }`), and how many type parameters it has where that tells two apart;
  - its imports: where, what each gives (a name; the name the imported file exports without one; or everything,
    but what it leaves out), whether who imports the file has it too, whether every file of the package has it;
  - its local names with the bytes where each is in effect, the names it exports under others, the files it names
    by path, the modules below it that are tests, the namespaces it says it is in;
  - the types its signatures name, and the bytes of each parameter's whole type.
- **Each language's rules of naming**: what joins a path, what marks a member, the roots (`crate`, `super`, `.`,
  `..`), what a module is (a file, a directory, a declared namespace, or no file at all), index names (`index`,
  `__init__`), endings (`.js`), names that only describe another file (`wallet.d.ts`), the roots of its own library
  (`std`, `java`), and how far a name reaches: inheritance, nested namespaces, types in parts, arity.
- **The packages**: each manifest's language and path, the name code calls it, its source roots and program
  directories, what it offers by name, its dependencies (name in code, package, where from, purpose, line), how far
  its code reaches, the workspaces it shares; and, by family of languages, the aliases for the project's own paths.
- The languages read, the paths not looked at, and the root, to read texts from.

## What it gives back

- **The project**: files by path; their declarations and code numbered across the project; packages, workspaces,
  languages and ignored paths as given. Asked of it: a file by path; a file's declarations and references; the
  package a file is in (its manifest's own, else the deepest of its language family that holds it); a declaration's
  path, what it is in outward, and its members, those written elsewhere too (`impl Wallet`, Go's receivers).
- **References**, by file, in the order written: the innermost declaration it is in, line, the name with an import
  alias replaced by what it imports (`use std::fs as f; f::read` is `std::fs::read`, whose import part is
  `std::fs`; an import of everything ends `::*`), where it leads (one file, several files, a package from outside,
  the language's own library, or unknown), the declaration when known, what it is outside the project when a file
  only passes it on, whether it is test code, whether an import says it. Where in its text a name may be cut into
  parts: `\Symfony\Process::run` at `\Symfony`, `\Symfony\Process` and all of it.
- **Declarations, completed**: the type of the project that owns each; the declaration a parameter's or a return
  type is, when it is one type of the project wholly (`Wallet.Kind` is no `Wallet`); parameters whose written type
  names nothing of the project.
- **One line of a declaration**: `pub method save(conn: &Conn, count: u32): u32`, `pub class Shop is Store { id: u32 }`.
- **Texts**: one for each declaration that is no test, no field, member of an enum or variable, and in no function;
  its name with the one around it, and its file's path with its lines and the attributes and comments right above,
  less the lines of those inside it that have their own and of test code. Its words: those of the name, three times,
  then those of the text; `save_wallet` is `save_wallet`, `save` and `wallet`. Questions are cut into words alike.
- **Mentions**: each name of a declaration written in code outside comments, where no declaration starts by that
  name on that line and no reference there leads to one of that name; one by innermost declaration and name, called
  where any is followed by `(` (`println!(` too).
- **Links between files**: how often code in one names what is in another, apart from tests, between two files
  that have a language; sure where the declaration is known (through a re-export, the file that declares it), unsure
  where only its file is. **Clusters** of files tied by sure links, each mention weighing less than the one before:
  the same for the same code, of two files or more, the largest first.

## Rules

**Test code.** A file below a module said to be test code (`#[cfg(test)] mod tests;`) is test code, and all in it.
References from test code, or named as test code, are test code.

**Manifests.** A manifest names each dependency but those for development and indirect ones, at its line, by the
name code calls it, else its package's. One from a directory of the project leads to that package's entry (what it
offers by no name, else its first source root, else its manifest); any other is that package from outside.

**Not linked.** A parameter or a local in effect at that byte is no reference (`conn` the parameter is not the import
`conn`). A member of the type around it (`self.save`) that type does not declare in that file is no reference. What
is declared in a function is taken for nothing else: `fn run(x: One) { struct One; take(One) }` is unknown twice,
`One` in another function is the outer one. Given (Kotlin's receiver) is unknown. A name nothing declares or imports
is the language's own (`len`): unknown. The declaration is said only where one file is; never of an overload
(`max(int, int)` and `max(double, double)`: the file, no declaration).

**Where a file names something.** A member of the type around it is what that type declares in the file; where it
may be a value too, else what the type inherits, else a value. Any other name, in order: what an import in the
nearest scope gives; what an enclosing module declares in the file (not what a type does: only its type reaches
that); the other files of its module (Go's package; not the nameless namespace); imports of everything (all that
lead to a declaration agree, else unknown; if none does, the only one that passes it on from outside); else, for a
name of several parts, where its path leads.

**Where a path leads.** A file's module is its path less the extension, an index name its directory, a declared
namespace wherever it is; a module may be several files. Roots are the file's own module or directory, the one
above, the package's source root or, in a program's directory, that program. The longest module that matches wins,
the rest is what it declares: `./wallet.js` is `./wallet`, `./models/index` is `./models`, `wallet.d.ts` is
`wallet` where nothing else is. A bare path is from here where the language says so, then the path aliases, then a
package: by its name, the longest, of those its manifest reaches (its own; in a workspace that links them, those
beside it). Two of one name are unknown. Where a module may be named in another (`from . import models`), its own
package's roots come first, then all: two that have it are unknown. In a package, first what it offers by that
name; one that lists all it offers has nothing else.

**What it leads to.** A module with nothing after it is its file, and of several files no declaration, its own file
first if it is one. After it, the longest name its files declare, renamed exports undone; a module written inside a
file also gives what it passes on from outside. A namespace in several files that none declares something of is
those files when nothing is after it, else unknown. Otherwise what the files pass on, each place once: one
declaration, or what it is outside. A path that leads into a package of the project to nothing there leads to its
manifest: the package is certain, what is in it may be there only once built. Else the dependency of that name the
nearest manifest has (those above too, where they count): from outside, unless it is a directory of the project;
else the language's own library by whole parts (`std::fs` is `std`, `stdx::Thing` and `javax.swing` are unknown);
else unknown.

**Where no file is a module (C#, Scala).** A declaration's name is its namespaces and what is around it, but not a
member of an `impl` nor a constructor named as its type. Where a manifest bounds its code (a .NET project), a file
sees only its project and those it references, on; manifests of one directory share it. `Policy` and `Policy<T>`
are two. Where a type is wanted only a type, an alias, or a module where the language has no classes fits; by a name
alone, what is in a type is meant only if nothing else is. One type written in parts (same kind, arity and project)
is one: it is in their files, and its member in the part that has it (`App.Db.Part` in two files). Looked up from
the innermost scope out (from outside the declaration where it is meant so): what is right in it; what an import
there gives, followed; what the types it extends have, where the language inherits (a class not from interfaces
where only the first is a class), and an unknown ancestor makes the name unknown; then imports every file of the
package has; then imports of everything: one declaration among them, else the namespaces around the file outward,
unless an import of everything outside the project hides them; then from the root. Nested namespaces have all
that is around them, and one imported inside a namespace must agree with what is around it. Where a namespace
has no other in it, only a last member may be left of a longer name, and only a value comes with everything.
`Color.Red`, where `Color` is a field of type `Color`, is the enum's `Red` where the language says so. A whole name
declared twice is not cut shorter: Scala's `cats.kernel.compat.Both` in two files is both files, `Both.one.more`
too, `compat.Gone` is unknown; `using Shop.Contrib` where `Shop` is in two files is unknown. A name found nowhere
declared is unknown; a namespace, its files.

**Types and owners.** An `impl` is owned by the type it names, a member of a type by it, a member of an `impl` by
the `impl`'s owner, a field a method declares (`self.x` in `__init__`) by the method's, the rest by the type said to
be theirs (`fun Wallet.total()`). A parameter is outside when nothing in its type leads to a file of the project or
starts at a root.

## No requirements

No reference from a file in no language, but a manifest's. No pick among several files, parts or overloads. No
part made again alone: all of it each time, the same for the same code, nothing written anywhere.
