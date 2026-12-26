---
name: design/isolation
description: Each part is designed as if it were a library for a stranger who knows nothing of its callers and cannot
  read its inside, and its documentation's example runs as a test; read it to take a tangle apart into such parts.
---

# Isolation

Every part of a program is written as if it were a library that someone outside will take and use: someone who knows
nothing of the program around it, and will never read its inside. What they get is its door: its name, its few public
operations, what each gives and refuses, and a short example of it in use. Where that is not enough to use it, the
part is not done, however well its inside is written.

What isolation asks of a part:

- It speaks its own words. Its operations take and give its own types and the language's, never a caller's: a part
  that takes the shop's whole order to read one price is the order's, not a part.
- It keeps its own promises. What is always true of it is true however it is called: it refuses what would break it,
  and says so in words a stranger understands.
- It hides how. Its fields, its order of steps, its caches and its shortcuts are its own; nothing outside depends on
  them, so they can change and no caller changes.
- It stands alone. Taken out of the program with its tests, it still makes sense and still passes them.
- It is shown in use. Its description leads with what it is and what it can be asked, and ends with an example that
  runs as a test: the example is what a stranger would write first, and the build fails when it stops being true.

A tangle is taken apart into such parts. What the tangled code does is said in sentences, one verb on one thing each,
and each sentence names a part. Each part is then designed alone, from its sentence and for its stranger, not from the
code it came out of, so that the old shape does not decide the new one. The code that was tangled becomes the plain
composition of the parts: a few calls in an order, each of which a reader understands from its door. Where the order
itself is the rule, the composition says why.

The test is a stranger. Given only a part's door, they write the calls for a task stated in plain words, say what
each operation gives back and when it refuses; given only the composing code and the doors of what it calls, they say
what it does and when each way out is taken. Every "cannot tell" is a fault of the door, and every question the code
cannot answer is a case to test: a stranger often finds what the author did not see.

What shows a part that is not isolated yet:

- Parameters that travel together through several functions: a part with no door yet; it is given one, and the
  functions become its operations.
- A type with no behaviour of its own, handed along so that others change its fields.
- A flag set in a loop that changes what the end means; ways out of one function that mean different things.
- A rule kept in a closure or a cut (`itself`, `parts[1..]`) that only the code explains.
- A description that names the parameters and says nothing of what is given, or why.
