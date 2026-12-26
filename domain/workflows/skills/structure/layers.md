# Layers

- A layer is a reason to change, not a kind of file. `controllers`, `helpers` and `types` are no layers.
- Write them the most general first. Each has a level, and may use only its own and those before it:
  `std` would mean the same in any project, `external` in another of a like domain, `domain` is what
  this one is about, `entrypoint` starts it and puts it together.
- Something `std` that names a thing of the domain is not `std`. Pass it in, or move it.
- An entrypoint reads its settings and connects the rest. Nothing uses an entrypoint.
- What speaks to the world (a database, HTTP, the file system, the clock) is in one place, held there with
  `confine`.
- A perfect architecture is where things can be added and removed, and nothing has to be modified. The spec
  defines that: where things go, how they have to be, and from where they may be used. Ask of every line: does
  the next feature, or the next library, have to edit it? Then it is a list of what is there today, and no rule.
- `"apps/*"` is better than a list of apps: the next one is held to the same without a change.
- A rule with no exception is worth ten with some. An `except` says that the layout is wrong, or the rule.
- Say what every instance has: `files { require "entity.rs" "queries.rs" }` makes the next one like the last.
- A type with more than 12 functions is several: `each "struct|enum|class" { has "method" max=12 }`. Give each
  part of what it does a type of its own, and have the parts know as little of each other as they can.
