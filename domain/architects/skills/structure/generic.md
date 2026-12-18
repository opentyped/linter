# Generic parts

Some code would mean the same in any project: the time now, a SHA-256 written in hex, a name cut into its words, a
directory found by walking up, a retry, a debounce. It is written inside a package of the domain because the domain
needed it first, and there it is found by nobody who needs it again, and written again.

A generic package is an extension of the standard library: what the language's own library could have had, and has
not. What it holds today may be small, and it stays in the repository; its field is not small. The field is large
enough that, as more of it is needed, the package could be split off and published as a library of its own, and
read as one: it is too general to be of the domain, and the repository keeps it only until it is worth publishing.
A client of a service is not this: it is external.

Generic behaviour is classified by what of the standard library it extends, and the package is named so: `time` for
the time now, as `std::time`; `fs` for a directory found by walking up; `hash` for a SHA-256 in hex; `text` for
a name cut into its words; `collections` for a map kept in order. Where the standard library has no such part, the
word is the field's, one word, as the standard library would have named it.

A package is named for a field, never for a word of one. A field is a body of knowledge one can be expert in, with
its own words, and mostly a reference that writes them down: the standard library, a language's syntax, a format, a
protocol. To find it, ask what one must know to write the code, and walk up from the word to whose words it is: a
doc comment is a kind of comment, a comment is a part of a language's source, and the source's syntax is a field. The
walk stops at the first word that holds many things to ask; that is the package, and what it does today is one of
them, below it. A package named for a word under a field, `doc` for the comments a file begins with, holds too little
because its name allows no more.

A package is not made on a word alone: it is shown. Before one is planned, its field is demonstrated, in four
parts, and a field that fails any part is not one: walk further up, or leave the code with its caller.

- Purpose: in one sentence, what the package serves, as its first line would say it if it were published: "Rust's
  syntax, read from text", not "reads the `//!` lines of a file".
- Boundary: what belongs in it and what does not, each with a case that is close: comments and attributes are
  Rust's syntax; what a rule makes of a doc comment is not. Its edge is where its field's reference ends. For a
  package that extends the standard library, the edge is drawn where the standard libraries draw theirs: look up
  which part of Go's and of Rust's would hold each thing you classify, and give the package that part's boundary
  and its name. A name cut into its words is Go's `strings` and Rust's `str`; a slash-separated path and the glob
  that matches it are Go's `path`. A word no standard library draws a part around, `word`, `util`, `doc`, is no
  boundary: what is under it is sorted into the parts that are.
- Extension: the things its field holds that a project would ask of it next, five or more, each one that fits under
  it without changing what is there: the items of a file, its attributes, its tokens, where a name is declared.
  Those are not built; they show that the name holds more than today's one thing.
- Publication: the library it would be, published apart, beside those that exist: its name, its one line, and the
  well-known library nearest to it. Where that nearest library already does the work, the package is not made: the
  library is used.

The field then says where it lives: the standard library's, as a generic package here; one a well-known library
already owns, used from that library, and nothing made; one of the domain, in the domain.

What is generic:

- It knows nothing of the domain: what it takes and gives are the language's own types, or its own, or those of other
  generic packages. Not one word of the domain is needed to say what it does.
- It reads as if the standard library had it: `time::now()` is true in any project, and as plain.
- It would be tested without anything of the project.

What is not, though it looks so:

- A rule of the domain in generic clothes: a glob whose meaning is the spec's, a path that is a module of a language.
  Its type is generic; what it is for is not.
- What a well-known library already does. It is not extracted, it is replaced: the library is used, as it is.
- What is large enough, or close enough to a service, to be a library of its own: that is external, and not planned
  here.

Where it goes:

- To the layer the spec says extends the standard library, as a package of its own named by the part it extends, that
  uses only the standard library and packages of that layer. The domain then uses it, and has nothing of it left.
- When there is enough of it for a package in the repository: when what is marked under one word is more than one
  thing to ask, or one thing written in two packages. A lone `now()` is marked, and waits: the next mark under `time`
  makes it a package.

A plan of extraction says the package and its one word; what moves into it, from where, and how it reads to who calls
it; what each caller changes; and the steps in their order: the package is made, what moves is moved, each caller
uses it, and what was left behind is gone.
