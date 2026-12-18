# Requirements: what a line of the spec says to whoever reads it

It holds one line of `arch.spec`, as the person wrote it, and hands it to who reads it: the spec itself for its own
words (`layer`, `rule`, `language`, `ignore`, `tests`, `describe`, `except`), and each rule for the line that asks
it to check (`names case="snake"`). Whatever was written and was never read is refused, so that no setting is
ignored in silence. It also names the four levels a layer may be described at, and gives what a rule or the spec
says of itself.

## What it is given

- **A line**, already read from the spec: its name (the first word: `names`, `each`, `layer`); its arguments in
  the order written; its properties, each a key and a value, no key twice; and the lines inside it, in order, each
  a line of the same kind. A value is a text, a whole number, a fraction, or yes or no (`#true`, `#false`); never
  nothing. `param 1 name="ctx" type="Context"` has the name `param`, the argument 1, and two properties.
- **That same line as text**, when a rule runs apart from the linter: what was given, written out by the linter
  and read back by the rule.
- **The text of a source file**, of which only its first lines matter.
- **A word** that should name a level: `domain`.

Nothing else: no disk, no clock, no setting of its own.

## What it gives back

- To who reads a line: its name; its arguments, as values or as texts; one argument as a text; a property by its
  key, as whatever the reader wants it to be, or none when the reader allows none; the lines inside it.
- Whether all that was written was read, or what was not.
- The line written out as text, and read back, the same: name, arguments in order, properties, lines inside.
- The levels, in order; the level a word names, or why it names none; the word of a level.
- What a source file says of itself.

A refusal is a sentence for the person who wrote the spec, and names the line it is of by its name (`names`,
`each`): the spec puts its own line number before it.

## Rules

**Arguments.** As values they are given as written, of any kind: `param 1`, `public #true`. As texts, each must be
a text: `avoids 3` is refused, with what was found. One argument as a text is exactly one: `returns` with none,
and `returns "A" "B"`, are both refused with "takes one name"; `returns "Result"` is `Result`.

**Properties.** A property is asked for by its key, and given as the kind the reader asks: a number, a text, yes
or no, a list. Three outcomes, kept apart:
- written, and of that kind: it is given (`max=40` asked as a number is 40);
- written, and of another kind: refused, saying the key is something else (`max="forty"`);
- not written: when the reader allows none, it is none (`case=` left out of `name "*_id"` is no case); when it
  does not, refused, saying the line takes `key=` (`except "a.rs"` without `reason=`).

What is to be done when a property is absent (no case, not required, any number) is the reader's to say; there
are no defaults here.

**Inside.** The lines inside are given in order, each with its own name, arguments, properties and lines inside:
`files { require "README.md"; only "*.rs" }` has two, `require` and `only`.

**Nothing in silence.** Once the reader is done, every part of what was written must have been read, at every
depth, or it is refused:
- arguments written that were never asked for, as values, texts or one text: `` `lines` takes no argument: 3 ``,
  with the first of them;
- a property never asked for: `` `names` has no property `cas` ``; when several, one of them, the same each time;
- lines inside that were never asked for: `` `tests` has nothing inside it, not `except` ``, with the first;
- then the same of each line inside, in order.

The arguments of a line are read as a whole: asking for them is reading all of them, and the reader refuses any
it did not want (one text refuses a second). Asking for the lines inside reads that there are lines inside, not
what each says: `outer { inner "x" }` with `inner` asked for and its `"x"` never read is refused as
`` `inner` takes no argument ``; once `inner`'s one text is read, nothing is left. Asking for a property reads it,
even when it is then refused. Asking for one that is absent reads nothing. Of a line, its arguments are judged
first, then its properties, then the lines inside: the first fault is the one told.

What was read is not carried with the line as text: a rule that receives a line has read nothing of it yet, and
answers for all of it.

**Levels.** A layer is described at one of four levels, the most general first:
- `std`: it would mean the same in any project, next to a standard library;
- `external`: another project of a like domain could use it as it is;
- `domain`: what this project is about;
- `entrypoint`: where it is started, and all is put together.

Each is written as that word, in small letters, and that word names it: `describe domain "what it is about"`. Any
other word is refused with the four listed in this order: `core` is "no level: std, external, domain,
entrypoint, the most general first". The four are given in that order, so that whoever has its own four (what a
rule is told of a file's place) has them the same, word for word and place for place. A level is shown as its
word: ` [domain]`.

**What a file says of itself.** It is the lines a file begins with that begin `//!`, the `//!` taken off and one
space after it, any further indentation kept, joined by line breaks. The first line that does not begin so ends
it, an empty line too; what comes after says nothing.
`//! One.` / `//!` / `//!     two` / (empty) / `//! not this` says `One.`, an empty line, `    two`. A file that
does not begin so says nothing. A rule says what it is so, from its own source, and so does the spec.

## No requirements

No line written back as spec text: the spec writes itself. No defaults for properties, and no check that a
property is one of a list: that is the reader's. No lines compared, copied or changed once given. No level written
in capitals (`Domain`) or any other way. No line numbers: the spec has them. No `#null`, and no number too large:
the spec refuses those before a line is made. No choice of which lines inside the reader is given: the spec keeps
`except` away from rules before the line is made.
