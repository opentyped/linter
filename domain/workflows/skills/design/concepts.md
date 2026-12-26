# Simple concepts

Simple is not few, and not short. Simple is one thing, not braided with another. A codebase may have hundreds of
concepts and be simple, when each can be understood alone; it may have ten and be hard, when each needs the others.

A simple concept:

- Can be said in one sentence, without "and", in words of the field and not of the code: what it is, not how it works.
- Is a thing or a value one can picture: a `Path`, a `Package`, a `Scope`. What is named by where, when or how (a
  `Lookup`, a `Pass`, a `Walker`, a `Context`) is a step of some work, or a bag for one.
- Has something of its own, and what can be asked of it follows from that. Who has nothing of its own, and only holds
  what belongs to others, is no thing.
- Needs few others to be understood, and those are simpler than it. A concept that needs a reader to know the whole
  program first is not simple, whatever its size.
- Changes for one reason. What it is, how it is found, how it is kept and how it is shown are four reasons.
- Has one meaning everywhere. A word that means one thing here and another there is two concepts with one name.

What braids, and how it is taken apart:

- A type whose fields fall in two groups, each used by its own functions: two types.
- A type whose fields are right together only in some cases, as a target and a node that is there only when the target
  is a file: it is one choice of cases, each holding what it needs, and then no state is written that cannot be. A
  constructor that takes any combination, and a bare number for what is a thing, are signs of it.
- A function with a flag, a mode or a kind that changes what it does: one function each.
- A piece of work spread as methods over a type made only to carry its inputs: the work is a function, or a method
  of the one thing it is about.
- The same question answered in two places, each a little differently: one concept is missing, and both use it.
- A concept that knows those that use it: it is the other way round.

What is no fault:

- Many types, many files, much code. A new concept that makes two simpler is a gain.
- A long function that does one plain thing. Length is not braiding.
- A concept of the field that is hard in itself. Say it simply, and leave it hard.
