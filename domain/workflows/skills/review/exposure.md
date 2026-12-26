---
name: review/exposure
description: Private functions are a sign of concepts hidden inside a module made to produce one thing; read it to mark
  each, keep the few that are true steps of one operation, and name the rest as parts with an interface of their own.
---

# Exposure

What a module hides, a user of it cannot have. A few hidden functions are the steps of one operation; many are a
sign that the module has no clear concepts inside, and is a mess made to produce one thing. Where the concepts are
well designed, they can be shown: a stranger could take each and use it, and it would make sense to them. So private
functions are kept as few as can be, and each one kept says why.

Private means whatever a user of the package cannot call: not only what has no visibility, but what is visible to the
crate, to the parent module, to the file alone.

What may stay private: a short step of exactly one public operation, which takes its owner's state and at most one
value more, and whose name makes sense only inside that operation. It has no sentence of its own a stranger would want.

What is a part, hidden:

- It takes three values or more. Values that travel together are one thing with no name yet.
- Several private functions take the same values. They are the operations of a type not yet made.
- It works mostly on one of its values: it reads that value's fields, asks it, builds from it. It is that value's
  operation, standing in the wrong place.
- It is called from more than one place, or what it does is a sentence a stranger would ask for. It is a concept,
  not a step.
- It is long, or branches much, and is still private. What is hard to get right is what most deserves a door and a
  test of its own.

A module whose functions are mostly private has no boundary inside: what it is made of was never named.

Each part found is named as it would be shown: its type, its few operations, what it gives and refuses, a line of it
in use. Where showing it would make no sense to a stranger, it is a step, and stays private: say why.
