# Slop

Slop is poor judgment that has become code. Each line may be right, and it runs; what is wrong is how the solution
was picked. The first idea that worked was kept, and every case after it was added beside it instead of finding the
concept that makes the cases one. It is not elegant, because nobody stepped back.

## How it was picked

- **Added, never changed.** A new path beside the old one, a second helper beside the first, a flag for the new case.
  Nothing moves, nothing goes. Code that is only ever added to is the clearest trace of it.
- **Solved where it hurt, not where it is.** A special case at the place it showed up, instead of the concept that is
  missing upstream. Count the `if`s that are exceptions: a better concept makes them disappear.
- **Named by where it sits, not by what it is.** A type made to carry the inputs of some work, named after a place, a
  manner or a step of an algorithm; a `Context`, a `Helper`, a `Resolver`, a word one cannot picture. It owns nothing,
  borrows what belongs to others, and its functions are the steps of one piece of work. Ask what it is when that
  work is not being done.
- **Two answers to one question.** The same question answered in two places, each a little differently, because the
  second was written without the first. An entity is missing that both should ask.
- **Hedged instead of decided.** Who did not know what can happen covers everything: a broad catch, a check of what
  cannot be null, a fallback that gives a default where it should fail, an option nobody sets. It looks careful; it is
  the absence of a decision. The fallback that looks like an answer is the worst of all.
- **Built for a future that was not asked for.** An interface with one that is it, a factory for one product, a layer
  that only passes calls on, a setting for a constant.
- **Right here, wrong for the whole.** Each file does the same thing its own way; the conventions of the code around it
  are not followed; what the language or a library already here does is written again by hand.

## What it leaves behind

- A function that only calls another, a type that only holds one, a comment that says what the next line says.
- A test that only says that the code is as it is written: nothing real could make it fail.
- What was left when its work was done: old ways beside new ones, switches for what was decided long ago.
- Names that would fit anything: `data`, `result`, `process`, `handle`, `manager`.

## How it is judged

- Say the problem in one sentence. Then say the simplest concept that solves it. Then look at what was built: the
  distance between the two is the slop.
- Ask whether it would look like this if it were written once, knowing all the cases. If not, it grew.
- Count the concepts a reader needs to follow one question through the code. Each that a better design would not need
  is slop, however well it is written.
- It is not slop because it is long, old, or not to your taste. Say what would be missed if it went, and what would
  stand in its place. If nothing simpler would, leave it.
