# Designing blind

What is designed from the code is the code sorted into smaller piles. What is designed from what is asked is what
the code should have been. So the design is made from the requirements alone, by one who has not seen the code.

- The goal is a strong object-oriented design that is clear to understand. Each concept is something one can
  picture, almost of the real world: it has something of its own, and what can be asked of it follows from that.
  No concept is made up to hold code: a bag of what belongs to others, or a step of some work given a name, is none.
- Name concepts as people in the field do: a compiler's `Symbol`, `Scope`, `Exports`; a shop's `Order`, `Cart`.
  A name of one's own is a sign that the concept is not one yet.
- A small number of strong concepts at each layer, but never one that changes for two reasons.
- Who knows whom goes one way only. No two concepts need each other, directly or through others: where they seem to,
  one is wrong, or a third is missing that both use.
- What can go wrong is in the type: "not here, look further", "not known, stop", "one of these" and "from outside"
  are answers of their own, and each unknown says why.
- What differs between cases is a kind of one thing, chosen once: each kind in a place of its own, and what they
  share written once.
- Where a process is a fixpoint, say so, and why it ends.
- Nothing more than is asked: a kind, a case, a check or a concept that no requirement needs is not designed. The
  design is as small as what the package must do; more concepts are right only where they make that plainer.
- Be concrete and decided: a design that cannot be written as pseudocode, or that leaves a question open, is not one
  yet.
