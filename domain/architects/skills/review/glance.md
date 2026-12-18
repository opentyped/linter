# At a glance

A path is read before the code is: `graph/name/terms.rs` is a promise of what is inside, and a reader who knows the
field acts on it. Where the promise is wrong, every reader is misled once, and the code is read to find out.

A path that reads well:

- Reads as a phrase, from the outside in, and the phrase is true: `graph/scope/binding.rs` is a binding of a scope of
  the graph. Each part narrows what the one before it says; none repeats it, and none says something else.
- Says what it holds, as a noun of the field: `scope`, `module`, `package`. A file in it is one thing of that: a
  `binding` in `scope`. An action is a verb only where the file is that action: `resolve.rs`.
- Is guessed right: one who has not opened it says what is in it, and is right. What would surprise them is in the
  wrong place, or the path says too little.

What reads badly:

- A part that names a kind of code, not a thing: `model`, `types`, `primitives`, `values`, `core`, `base`, `common`.
  It says how the code was sorted, not what it is about.
- A part that is true of one thing in it, and taken for all: a module `name` that holds the words of a text, a span
  and an id, because names were the first of them.
- A word with two meanings in one path, or one thing under two words in two paths: `space` for a kind of name and
  for a namespace; `site`, `place` and `location` for one thing.
- A name that only the code explains: `Sight`, `Known`, `Opened`. If the reader needs the code to know what it is,
  the name has not said it.
- A part repeated as a prefix below it: `graph/graph_index.rs`, `scope/ScopeChain`.

A way to fix it is a path that would have been guessed right, and it is said with the finding: where it goes, what it
is called, and what goes with it.
