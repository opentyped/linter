# Taking apart what is there

- Design first, from what is asked, without looking at the code. Sorting what is there into smaller piles gives smaller
  piles. When a choice matters, have several design it who do not know of each other: what they agree on is likely
  right, and where they differ a requirement is missing.
- Write down the cases it has to survive before the types. One that needs an exception for a case is the wrong design.
- Save what the old code answers, on real projects and not on examples, before the first change.
- Build the new beside the old, and compare every answer. Each difference is explained: the old was wrong, or the new
  is. "Nearly the same" is not explained.
- The old answers are no truth. Where there is something that knows, as a compiler, compare with that too.
- One entity at a time, the simplest first. When the new one answers, the old code goes in the same change: there are
  never two ways to do one thing.
- Behaviour and structure do not change in one step.
- An exception to a rule, to be done sooner, is how it became what it is.
