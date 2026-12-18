# Generic parts

Some code would mean the same in any project: the time now, a SHA-256 written in hex, a name cut into its words, a
directory found by walking up, a retry, a debounce. It is written inside a package of the domain because the domain
needed it first, and there it is found by nobody who needs it again, and written again.

A generic package is an extension of the standard library: what the language's own library could have had, and has
not. It is small, and stays in the repository: too small to be a library of its own, published apart, and too
general to be of the domain. A library that is worth publishing, or a client of a service, is not this: it is
external.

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
