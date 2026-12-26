# Dependencies

What uses what is a graph, and it flows one way: from where a program starts, through what it is about, to what any
project could use, down to the standard library. `main → domain → external → std`. Each node uses only those below
it; nothing below knows what is above.

The graph has levels, and the flow holds at each:

- The layers of the spec, and their level: `entrypoint`, `domain`, `external`, `std`.
- The packages of each layer, and within the domain, its domains in their order: each uses only those before it.
- The modules of each package: its files and directories, one under another.
- The types and functions of each module.

A circle is never right at any level: two that need each other are one thing, or a third is missing that both use.
A rule finds circles between files, and between the modules of a package whatever files they go through; one between
types in one file is found only by looking.

What breaks the flow though no circle is there:

- A thing at the wrong level: code in the domain that would mean the same in any project pulls the domain down into
  std, and what uses it sideways. It moves to its level.
- An edge that skips: an app that reaches past the domain into what the domain keeps for itself.
- An edge sideways: one domain into the insides of another of the same level, where it should go through what the
  other gives.
- A diamond that should be a line: two that use each other's neighbours where one of them should use the other.
- A dependency taken where it should be given: a low thing that reaches up for a clock, a file, the environment,
  where the one above should pass it in.

How a wrong edge is turned:

- Move the thing to where its level is.
- Find the third concept that both sides use, and put it below both.
- Pass in what was reached for: the one above gives a value, or something behind a small interface of the lower one.
- Merge two that cannot be told apart without each other.

What can be held by a rule is held by one: a `uses` that names only what is below, `cycles "instances"` where the
instances of a layer must not use each other in a circle, `cycles "modules" "crates/*/src/*"` for the modules of every
package, every layer with its level for `flow`. The architect finds the flow; the spec keeps it.
