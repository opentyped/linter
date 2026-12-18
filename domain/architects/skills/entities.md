# Entities

What one is:

- Something one can picture. Think of a vector: who hears the word knows that it has a length and a direction,
  and can be added and turned. `File`, `Package`, `Symbol` and `Scope` are so; `Above`, `Settle` and `Door` are not.
- It answers for one thing: one sentence, without an "and", of what it keeps true that nobody else can break. When
  there is nothing to keep true it is data, and has no functions but those that show it.
- It is an object: it has something of its own, and what it can be asked follows from that. `function.callers()`,
  and not `Uses(graph).of(function)`.
- A thing and the place where it is written are two: a class in three files is one class.
- One idea has one type, and one type one idea. Where the same question is answered by two pieces of code, an entity
  is missing: look for what both do, and not for how to share their helpers.
- What can go wrong is in the type. "Not here, look further", "not known, stop", "one of these" and "from outside"
  are four answers, and no `None`.

What it can be asked:

- The questions others have, in their words. A function only its own file calls is not among them.
- It takes and returns entities. A number, a text or a list says what something is made of: `Name`, `Path`, `Span`.
- The smallest unit that means something is one too: a kind of user is an enum, and no text; each such kind is
  modelled.

How they work together:

- Compose: primitives that know of nothing else, structures of them, and last the glue that reads, builds and shows.
- What several can do, and is no thing by itself, is a trait, an interface.
- Take a known pattern where there is the problem it is for, and say which problem. A chain of responsibility is for a
  question one hands on to the next; a composite for a whole that is asked like its parts; a strategy for what differs
  while the rest stays; a facade for the one door to many. Without the problem it is one more thing to understand.
- Who knows each other in a circle is one knot, and no layers: say so, and keep it small, instead of hiding it.

Its name:

- A noun, the one others in the field use, and not a better one of your own.
- Never where code was put, or what is done: no `Manager`, `Handler`, `Helper`, `Context`, `Info`.
- Give the names alone to two who have seen no code, and let them say what they would ask of each, and how sure they
  are that others picture the same. What both are unsure of is renamed. It finds bad names; it proves no good entity.
