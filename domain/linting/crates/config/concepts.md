# Concepts: a line of the spec, and what it says to its reader

A `Line` is a form. Its reader asks for its parts, and each part is marked read as it is given. When the reader is
done, whatever was left unread is a `Refusal`. Apart from the form there are two small things the spec needs: the
four `Level`s, and the `Doc` a file begins with.

## 1. The concepts

### What is written

| Concept | What it is | What it alone answers for | Holds | Can be asked | Needs |
|---|---|---|---|---|---|
| `Name` | the first word of a line | how a refusal names its line | a word: `names` | its word; shown as `` `names` `` | — |
| `Key` | the key of a property | how a property is named in a refusal | a word: `case` | its word; shown as `` `case=` `` | — |
| `Value` | a value written in the spec | being exactly one of four kinds | `Whole` (64-bit signed), `Fraction` (finite 64-bit float), `Text` or `Flag` | which it is; shown as the spec writes it: `3`, `0.5`, `"forty"`, `#true` | — |

### What a reader may want a value to be

`Kind`: what a reader wants a property to be. It alone answers whether a value is one of it. Each kind is asked
`called`, the words of a refusal (`a whole number`), and `from(value)`, which gives the reader's thing, or none. It
needs `Value`. There are five, given in section 5.

### Levels, and what a file says of itself

| Concept | What it is | What it alone answers for | Holds | Can be asked | Needs |
|---|---|---|---|---|---|
| `Level` | how general a layer is | the four levels, their order, their words | `Std`, `External`, `Domain` or `Entrypoint` | `Level::ALL`, most general first; `Level::named(word)` → a level, or a `NoLevel`; `word()` → `domain`; shown as `` [domain]`` | — |
| `NoLevel` | why a word names no level | the sentence of that refusal | the word | shown as `` `core` is no level: std, external, domain, entrypoint, the most general first `` | `Level` |
| `Doc` | what a file says of itself | which lines of a file are its own words | the text, its `//!` taken off | `Doc::of(source)` → a doc, or none; `text()` | — |

### What can go wrong

`Fault`: what is wrong in a line, said before the line is named. It alone answers for the words of each refusal.
It needs `Name`, `Key`, `Value`, `Kind` and `NoLevel`. Exactly one of these:

| Fault | Holds | Sentence after the line's name |
|---|---|---|
| `NotText` | the value found | `takes texts, not 3` |
| `NotOne` | — | `takes one name` |
| `WrongKind` | key, the kind asked, value found | ``takes `max=` as a whole number, not "forty"`` |
| `Missing` | key | ``takes `reason=` `` |
| `UnreadArgument` | the first argument | `takes no argument: 3` |
| `UnreadProperty` | the first unread key, in the order written | ``has no property `cas` `` |
| `UnreadInside` | the name of the first line inside | ``has nothing inside it, not `except` `` |
| `NoLevel` | the `NoLevel` | ``: `core` is no level: std, external, domain, entrypoint, the most general first`` |

`Refusal`: what the person who wrote the spec is told of one line. It holds a `Name` and a `Fault`, and is shown as
the name, then the fault's sentence: `` `avoids` takes texts, not 3 ``. It carries no line number: the spec writes
that before it. It needs `Name` and `Fault`.

`Unreadable`: why a text is not a line. It holds that why, and is shown as it. It is not a `Refusal`: the linter
wrote the text, not the person. It needs nothing.

### Entities, each with what of it was read

The marks are the state here. A mark only ever goes from unread to read. Two lines written the same are still two
lines, each read on its own. A line is never compared, copied or changed.

- **`Arguments`**: the values written after a line's name, read as a whole. It holds them in order and one mark.
  Every ask marks all of them read, even an ask that is then refused. It is asked `values()` → the values;
  `texts()` → the texts, or `NotText` with the first that is not one; `text()` → the one text, `NotOne`, or
  `NotText`, count judged before kind; `unread()` → the first argument if never asked, or none. It needs `Value`
  and `Fault`.
- **`Property`**: one key with its value, as written on a line. It holds a `Key`, a `Value` and one mark. It is
  asked `key()`; `read(kind)` → the thing, or `WrongKind` with its key, the kind and its value, marking it read
  either way; `is_read()`. It needs `Key`, `Value`, `Kind` and `Fault`.
- **`Properties`**: the properties written on a line. It holds each `Property` in the order written, no key twice.
  It is asked `get(key, kind)` → the thing, `Missing`, or `WrongKind`; `find(key, kind)` → the thing, none, or
  `WrongKind`; `unread()` → the key of the first property in the order written that is not read, or none. Asking
  for a key not written marks nothing. It needs `Property`, `Key`, `Kind` and `Fault`.
- **`Line`**: one line of the spec, as written. It alone answers for the line as a whole: it names each fault of
  its parts in a `Refusal`, and is what is written as text. It holds a `Name`, `Arguments`, `Properties`, the
  lines inside in order, and one mark: whether the lines inside were asked for. It is asked:
  - `name()`;
  - `values()`, `texts()`, `text()`, `get(key, kind)`, `find(key, kind)`: its parts' answers, each fault a
    refusal of its name;
  - `inside()` → the lines inside, in order, marking only that they were asked for;
  - `refuse(fault)` → a refusal of this line, for a fault its reader finds (a `NoLevel`);
  - `unread()` → the first refusal of what was never read, or none;
  - `to_text()` → the line as text; `Line::from_text(text)` → a fresh line that has read nothing, or `Unreadable`.

  It needs `Name`, `Arguments`, `Properties`, `Value`, `Kind`, `Fault`, `Refusal`, `Unreadable`, and `Line` for
  the lines inside.

## 2. How the smaller make the larger

```
Line
├── Name
├── Arguments ── Value*
├── Properties ── Property* ── Key, Value
└── Line*                                (inside: a line is made of smaller lines, a tree)
Refusal ── Name, Fault
Fault ── Name, Key, Value, Kind, NoLevel
Kind ── Value
NoLevel ── Level            Doc            Unreadable
```

## 3. The order

| Layer | Concepts | Uses |
|---|---|---|
| 0 | `Name`, `Key`, `Value`, `Level`, `Doc`, `Unreadable` | nothing |
| 1 | `Kind`, `NoLevel` | `Kind`: `Value`. `NoLevel`: `Level` |
| 2 | `Fault` | `Name`, `Key`, `Value`, `Kind`, `NoLevel` |
| 3 | `Refusal`, `Arguments`, `Property` | `Refusal`: `Name`, `Fault`. `Arguments`: `Value`, `Fault`. `Property`: `Key`, `Value`, `Kind`, `Fault` |
| 4 | `Properties` | `Property`, `Key`, `Kind`, `Fault` |
| 5 | `Line` | layers 0–4, and the lines inside |

Every need points to a lower layer. `Arguments`, `Property` and `Properties` do not know the line they belong to:
they give a `Fault`, what went wrong before anyone is named, and the `Line` names it. `Level` does not know `Fault`:
it gives a `NoLevel`, which the fault holds. The one self-reference is a `Line` holding the lines inside it: a tree,
one concept.

Modules, none needing one above it: `written` (`Name`, `Key`, `Value`); `kind` (`Kind` and its five); `level`
(`Level`, `NoLevel`); `doc` (`Doc`); `refusal` (`Fault`, `Refusal`); `line` (`Arguments`, `Property`,
`Properties`, `Line`, `Unreadable`). `level` and `doc` stand alone: the spec and rules use them without a line.

## 4. Main flows

```
a reader reads its line                       -- names case="snake" max=40
  case = line.find(key case, Text)            -- "snake" | none | refusal
  max  = line.get(key max, Whole)             -- 40 | refusal
  for inner in line.inside(): read inner      -- each the same way
whoever holds the line, once the reader is done:
  line.unread()                               -- none, or the one refusal told

line.get(key, kind):
  properties.get(key, kind)
    p = properties' property at key   or   -> Missing(key)
    p.read(kind)
      mark p read
      kind.from(p's value)            or   -> WrongKind(key, kind, value)
  a fault f                                -> Refusal(name, f)

line.find(key, kind):
  properties.find(key, kind)
    p = properties' property at key   or   -> none
    p.read(kind)                              -- as in get
  a fault f                                -> Refusal(name, f)

line.texts():                                 -- avoids "a" "b"
  arguments.texts()
    mark all read
    the first that is not a Text v         -> NotText(v)
    the texts
  a fault f                                -> Refusal(name, f)

line.text():                                  -- returns "Result"
  arguments.text()
    mark all read
    count is not 1                         -> NotOne
    the one is not a Text v                -> NotText(v)
    the text
  a fault f                                -> Refusal(name, f)

line.values():
  arguments.values()
    mark all read
    the values, as written

line.unread():
  arguments.unread() is a                  -> Refusal(name, UnreadArgument(a))
  properties.unread() is k                 -> Refusal(name, UnreadProperty(k))
    the first p in order where not p.is_read() -> p.key()
  inside never asked, first is l           -> Refusal(name, UnreadInside(l.name()))
  for inner in inside, in order:              -- reached only when asked, or none inside
     inner.unread() is r                   -> r
  none

the spec reads a level                        -- describe domain "what it is about"
  Level::named(word)
    one of Level::ALL whose word() is word -> that level
    else                                   -> NoLevel(word)
  a NoLevel n                              -> line.refuse(Fault::NoLevel(n))

running a rule apart:
  linter: t = line.to_text()
  rule:   line = Line::from_text(t)   or Unreadable
          the rule reads line;   line.unread()

Doc::of(source):
  for each line of source, from the first, while it begins //!:
     take off //!, then one space if one follows
  no such line                             -> none
  else those lines, joined by line breaks
```

`unread` ends: a line is a finite tree, and each step goes one line down. Nothing here is a fixpoint.

## 5. Where the cases differ

**`Kind`.** It is closed: these five are what readers ask. Each answers `called` and `from(value)`:

| Kind | `called` | Takes | Gives |
|---|---|---|---|
| `Whole` | `a whole number` | a `Whole` | it |
| `Fraction` | `a fraction` | a `Fraction`, or a `Whole`: every whole number is a fraction | it as a fraction |
| `Text` | `a text` | a `Text` | it |
| `Flag` | `yes or no` | a `Flag` | it |
| `List` | `a list` | a `Text` | its items, split at `,`, white space taken off each item's ends |

Of a `List`, the empty text is the empty list, and an empty item is an empty text, for the reader to judge. A sixth
kind is one more case with its two answers; `Property` and `Properties` do not change. Defaults, and whether a text
is one of a list, are the reader's.

**`Value`.** It is closed: these four are what the spec writes. A fifth would be added to `Value`, to its show and
its text form, and to the kinds that take it.

**`Fault`.** It is closed: one case each, each with its own sentence, in one place. A new fault is one more case
and its sentence; nothing that makes the others changes.

## Decided

- Whoever holds the line when the reader is done asks `unread`. For a rule run apart, that is the rule's side,
  which read the line back.
- When several properties were not read, the one told is the first in the order written. The order survives the
  text.
- Asking for the lines inside marks only that they were asked for. Every line inside is given; none is chosen.
- A number is asked as a whole number or as a fraction, as the reader wants it: `max=0.5` asked as a whole number
  is refused as ``takes `max=` as a whole number, not 0.5``.
- `Missing` names the key alone, as the requirement says: ``takes `reason=` ``.
- The read mark of a property is the property's own: it is read once asked for by its key, whether it is then
  given or refused.
- A text value is shown in double quotes, escaped as KDL escapes a quoted string. A fraction is shown in the
  shortest form that reads back to the same number, always with a point: `0.5`, `2.0`. A fraction is finite: the
  spec gives no number too large, and no `#inf`, `#-inf` or `#nan`.
- The text form is JSON: `{"name", "arguments": [values], "properties": {key: value, in order}, "inside": [lines]}`,
  those four fields and no other. A text is a JSON string, a whole number an integer, a fraction a number with a
  point or an exponent, yes or no a boolean. Anything else is `Unreadable`: `null`, a key twice, a field missing or
  added, a whole number past 64 bits. Read back, a line has read nothing, and its name, arguments, properties and
  lines inside are those written out.
- A level is shown as a space and its word in brackets, `` [domain]``, as the requirement shows it; `word()` is the
  word alone, `domain`. The four are given in `Level::ALL`, and nothing else of their order is asked.
- `NoLevel` is the level's own answer of why. The spec turns it into a refusal of its line with `line.refuse`,
  shown as `` `describe`: `core` is no level: std, external, domain, entrypoint, the most general first ``.
- A `Doc` line begins with `//!` at its very first character. A line ends at `\n`, and a `\r` before that is part
  of the break. Only one space after `//!` is taken off; a tab after it is kept. `//!` alone is an empty line of the
  doc.
