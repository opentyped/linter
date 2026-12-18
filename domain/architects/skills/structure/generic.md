# Generic parts

Some code would mean the same in any project: the time now, a SHA-256 written in hex, a name cut into its words, a
directory found by walking up, a retry, a debounce. It is written inside a package of the domain because the domain
needed it first, and there it is found by nobody who needs it again, and written again.

What is generic:

- It knows nothing of the domain: what it takes and gives are the language's own types, or its own, or those of other
  generic packages. Not one word of the domain is needed to say what it does.
- It has a name of the field, one word, under which it would be a library of its own: `time`, `digest`, `case`,
  `glob`, `retry`. `time::now()` reads true in any project.
- It would be tested without anything of the project.

What is not, though it looks so:

- A rule of the domain in generic clothes: a glob whose meaning is the spec's, a path that is a module of a language.
  Its type is generic; what it is for is not.
- What a well-known library already does. It is not extracted, it is replaced: the library is used, as it is.

Where it goes:

- To the layer the spec says would mean the same in any project, as a package of its own named by its one word, that
  uses only packages of that layer. The domain then uses it, and has nothing of it left.
- When it is large enough to stand: when what is marked under one name is more than one thing to ask, or one thing
  written in two packages. A lone `now()` is marked, and waits: the next mark under `time` makes it a package.

A plan of extraction says the package and its one word; what moves into it, from where, and how it reads to who calls
it; what each caller changes; and the steps in their order: the package is made, what moves is moved, each caller
uses it, and what was left behind is gone.
