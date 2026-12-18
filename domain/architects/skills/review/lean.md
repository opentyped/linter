# Lean

Code is as simple as what it must do, and no simpler. What it does beyond that is paid for by every reader, every
change and every test, and it was never asked for.

What it must do is told by what is asked of it: the requirements, where there are some, and the users at the end of
its callers: a command, a tool, a page, a rule. A feature is needed where one of them needs it; it is nice to have
where nobody does, however reasonable it looks.

What is often nice to have, and seldom needed:

- An option, a flag or a mode that no caller sets, or all callers set alike.
- A fallback for a case that does not happen: a second way to find what the first always finds.
- A cache, a pool, a parallel path, where nothing was measured to be slow.
- A format, a version or a kind more than are used: two outputs where one is read.
- A guard against what the types already rule out, a check done twice, an error nobody acts on told in detail.
- Generality for later: a trait with one type, a parameter with one value, a registry of one.
- A special case that the general case covers.

What makes a file hard to understand, besides its features:

- How much a reader must hold at once: the concepts it needs, the state it keeps, the cases it tells apart.
- Control that turns: branches inside branches, early outs of several kinds, flags carried down.
- Work spread over several places that must be read together to know what happens.
- What is said only by the code: an order that matters and is not said, a value that means something.

Long is not hard: a long file that does one plain thing is simple. A short one that braids five cases is not.

To take away is the fix more often than to rewrite: a feature that goes takes its code, its tests and its cases with
it. Say what goes, what it saves, and what a user loses, which is nothing when it was not needed.
