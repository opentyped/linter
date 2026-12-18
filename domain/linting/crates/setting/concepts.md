# Concepts: a line of the spec, and what it says to its reader

A line is a form, the `Config` its rule is given. Its reader asks for its parts, and each part is marked read as it
is given. When the reader is done, whatever was left unread is a `Refusal`. Apart from the form there are two small
things the spec needs: the four `Level`s, and the doc a file begins with.

The type of a line is `Config`, not `Line`: `sdk` gives both to every rule, and its `Line` is already a line of a
source file. The spec reads its own words (`layer`, `rule`, `describe`…) with its own reader of KDL, and makes a
`Config` only of a line a rule checks.

## 1. The concepts

### What is written

| Concept | What it is | What it alone answers for | Holds | Can be asked | Needs |
|---|---|---|---|---|---|
| name | the first word of a line | how a refusal names its line | a `String`: `names` | — | — |
| key | the key of a property | how a property is named in a refusal | a `String`: `case` | — | — |
| `Fraction` | a number with a fraction | being finite | a 64-bit float | `Fraction::new(number)` → one, or none when not finite; its number | — |
| `Value` | a value written in the spec | being exactly one of four kinds | `Whole` (64-bit signed), `Fraction`, `Text` or `Flag` | which it is; shown as the spec writes it: `3`, `0.5`, `"forty"`, `#true`; as JSON | `Fraction` |

A name and a key are their text: nobody asks more of them, and each refusal writes them in its own sentence.

### What a reader may want a value to be

The kind a reader wants is its own type, read through serde's `Deserialize`: `u32`, `usize`, `String`, `bool`, and
what reads itself from a text, as `word::Case` and the `each` rule's `Pattern` do by their `FromStr`. What may be
left out is an `Option` of it. Whether a value is of the kind is the type's answer, in serde's words. A new kind is
a new type that is `Deserialize`; nothing here changes.

### Levels, and what a file says of itself

| Concept | What it is | What it alone answers for | Holds | Can be asked | Needs |
|---|---|---|---|---|---|
| `Level` | how general a layer is | the four levels, their order, their words | `Std`, `External`, `Domain` or `Entrypoint` | `word.parse()` → a level, or a `NoLevel`; shown as its word, `domain`; compared, the most general least | — |
| `NoLevel` | a word that names no level | the sentence of that refusal | the word | shown as `` `core` is no level: std, external, domain, entrypoint, the most general first `` | `Level` |
| doc | what a file says of itself | which lines of a file are its own words | — | `doc(source)` → the text, its `//!` taken off; empty when there is none | — |

### What can go wrong

`Fault`: what is wrong in a line, before the line is named. It alone answers for the words of each refusal: it is
shown as what is said after the line's name. It needs `Value`, and serde's error. Exactly one of these:

| Fault | Holds | Told, of `` `x` `` |
|---|---|---|
| `NotText` | the value found | `` `x`: expected text, found 3 `` |
| `NotOne` | — | `` `x` takes one name `` |
| `WrongKind` | the key, and serde's error | `` `x`: `max` is something else: invalid type: string "forty", expected u32 `` |
| `MissingProperty` | the key | ``` `x` takes `max=` ``` |
| `UnreadArgument` | the first argument | `` `x` takes no argument: 3 `` |
| `UnreadProperty` | the key of the first unread | ``` `x` has no property `cas` ``` |
| `UnreadInside` | the name of the first line inside | ``` `x` has nothing inside it, not `except` ``` |

`Refusal`: what the person who wrote the spec is told of one line. It holds the line's name and a `Fault`, and is
shown as one sentence: the name, then the fault's words. It carries no line number: the spec writes that before it.
`sdk`'s refusal, any sentence a rule says, takes one as its sentence. It needs `Fault`.

### Entities, each with what of it was read

The marks are the state here. A `Mark` only ever goes from unread to read. It is a `OnceLock`, as the spec's checks,
which hold their lines, are shared by threads; it is never written into text, so a line read back from text has
read nothing. Two lines
written the same are still two lines, each read on its own.

- **`Arguments`**: the values written after a line's name, read as a whole. It holds them in order and one mark.
  Every ask marks all of them read, even an ask that is then refused. It is asked `values()` → the values;
  `texts()` → the texts, or `NotText` with the first that is not one; `text()` → the one text, `NotText`, or
  `NotOne`, kind judged before count; `unread()` → the first argument if never asked, or none. It needs `Value`,
  `Mark` and `Fault`.
- **`Property`**: the value written after a key. It holds a `Value` and one mark. It is asked `read::<T>()` → the
  value as a `T`, or serde's error, marking it read either way; `is_read()`. It needs `Value` and `Mark`.
- **`PropertyMap`**: the properties written on a line, by key. It is asked `get::<T>(key)` → the `T`;
  `MissingProperty` when not written and `T` takes nothing (an `Option` takes nothing, as `None`); or `WrongKind`.
  Asking for a key not written marks nothing. `unread()` → the key of a property not read: the first by key, the
  same each time. It needs `Property` and `Fault`.
- **`Config`**: one line of the spec, as written. It alone answers for the line as a whole: it names each fault of
  its parts in a `Refusal`, and is what is written as text. It holds a name, `Arguments`, a `PropertyMap`, the lines
  inside in order, and one mark: whether the lines inside were asked for. It is asked:
  - `name()`;
  - `values()`, `texts()`, `text()`, `prop::<T>(key)`: its parts' answers, each fault a refusal of its name;
  - `inside()` → the lines inside, in order, marking only that they were asked for;
  - `unread()` → the first refusal of what was never read, or none.

  It is `Serialize` and `Deserialize`, which is its text. It needs `Arguments`, `PropertyMap`, `Value`, `Mark`,
  `Fault`, `Refusal`, and `Config` for the lines inside.

## 2. How the smaller make the larger

```
Config
├── name
├── Arguments ── Value*, Mark
├── PropertyMap ── key → Property ── Value, Mark
├── Config*                              (inside: a line is made of smaller lines, a tree)
└── Mark                                 (whether the lines inside were asked for)
Refusal ── name, Fault
Fault ── Value, key, serde's error
NoLevel ── Level            doc
```

## 3. The order

| Layer | Concepts | Uses |
|---|---|---|
| 0 | `Fraction`, `Mark`, `Level`, `doc` | nothing |
| 1 | `Value`, `NoLevel` | `Value`: `Fraction`. `NoLevel`: `Level` |
| 2 | `Fault` | `Value` |
| 3 | `Refusal`, `Arguments`, `Property` | `Refusal`: `Fault`. `Arguments`: `Value`, `Mark`, `Fault`. `Property`: `Value`, `Mark` |
| 4 | `PropertyMap` | `Property`, `Fault` |
| 5 | `Config` | layers 0–4, and the lines inside |

Every need points to a lower layer. `Arguments`, `Property` and `PropertyMap` do not know the line they belong to:
they give a `Fault`, or serde's error, and the `Config` names it. `Level` does not know `Fault`: it gives a
`NoLevel`, which the spec holds in its own reason. The one self-reference is a `Config` holding the lines inside it:
a tree, one concept.

Modules, none needing one above it: `fraction`, `value`, `mark`, `level` (`Level` and its
`NoLevel`), `doc`, `fault`, `refusal`, `arguments`, `property`, `properties` (`PropertyMap`), `config`. `level` and
`doc` stand alone: the spec and rules use them without a line.

## 4. Main flows

```
a reader reads its line                          -- names case="snake" max=40
  case: Option<Case> = config.prop("case")?      -- snake | none | refusal
  max: u32 = config.prop("max")?                 -- 40 | refusal
  for inner in config.inside(): read inner       -- each the same way
whoever holds the line, once the reader is done:
  config.unread()                                -- none, or the one refusal told

config.prop::<T>(key):
  properties.get::<T>(key)
    p = the property at key          or   -> T from nothing (None), or MissingProperty(key)
    p.read::<T>()
      mark p read
      T from p's value, by serde     or   -> WrongKind(key, serde's error)
  a fault f                               -> Refusal(name, f)

config.texts():                                  -- avoids "a" "b"
  arguments.texts()
    mark all read
    the first that is not a Text v        -> NotText(v)
    the texts
  a fault f                               -> Refusal(name, f)

config.text():                                   -- returns "Result"
  arguments.text()
    arguments.texts()                     -> NotText(v), as above
    count is not 1                        -> NotOne
    the text
  a fault f                               -> Refusal(name, f)

config.values():
  arguments.values()
    mark all read
    the values, as written

config.unread():
  arguments.unread() is a                 -> Refusal(name, UnreadArgument(a))
  properties.unread() is k                -> Refusal(name, UnreadProperty(k))
    the first by key that is not read
  inside never asked, first is l          -> Refusal(name, UnreadInside(l's name))
  for inner in inside, in order:             -- reached only when asked, or none inside
     inner.unread() is r                  -> r
  none

the spec reads a level                           -- describe domain "what it is about"
  word.parse::<Level>()
    the one of the four whose word is word -> that level
    else                                  -> NoLevel(word)
  a NoLevel n                             -> the spec's refusal of its line, holding n

running a rule apart:
  host: t = serde_json::to_string(config)
  rule: config = serde_json::from_str(t)     -- has read nothing
        check(config, …);  config.unread()

doc(source):
  for each line of source, from the first, while it begins //!:
     take off //!, then one space if one follows
  those lines, joined by line breaks         -- empty when there is none
```

`unread` ends: a line is a finite tree, and each step goes one line down. Nothing here is a fixpoint.

## 5. Where the cases differ

**What a reader wants.** It is open: any type that is `Deserialize`. A reader that wants a text in a form of its
own (a case, a pattern) gives its type a `FromStr`, and a `Deserialize` by it; then its fault is told with the line
and the key like any other.

**`Value`.** It is closed: these four are what the spec writes. It is read back from JSON trying a whole number
first, as a fraction would take `3` too. A fifth would be added to `Value`, to how it is
shown and to its JSON, and to the spec, which reads KDL into it.

**`Fault`.** It is closed: one case each, each with its own words, in one place. A new fault is one
more case and its sentence; nothing that makes the others changes.

## Decided

- Whoever holds the line when the reader is done asks `unread`. For a rule run apart, that is `sdk`, on the rule's
  side, which read the line back.
- When several properties were not read, the one told is the first by key: the properties are kept by key, and
  the requirement asks one, the same each time.
- Asking for the lines inside marks only that they were asked for. Every line inside is given; none is chosen.
- `text()` judges kind before count, as the code did: `returns 3 4` is `` `returns`: expected text, found 3 ``.
- A property not written, asked for as what may not be left out, names the key alone, as the requirement says:
  `` `lines` takes `max=` ``. Serde's words are told only of a value written of the wrong kind, and are the
  words of that refusal: `` `lines`: `max` is something else: invalid type: string "forty", expected u32 ``.
- The read mark of a property is the property's own: it is read once asked for by its key, whether it is then
  given or refused.
- A value is shown as the spec writes it: yes or no as `#true` and `#false`, a text in double quotes and a number as
  JSON writes them, which for what the spec takes is as KDL writes them: `0.5`, `2.0`. A fraction is finite: the spec
  gives no number too large, and no `#inf`, `#-inf` or `#nan`.
- The text is the JSON serde makes of a `Config`: `{"name", "arguments": [values], "properties": {key: value},
  "inside": [lines]}`. A text is a JSON string, a whole number an integer, a fraction a number with a point or an
  exponent, yes or no a boolean. It is not checked when read back: the linter wrote it. Read back, a line has read
  nothing, and its name, arguments, properties and lines inside are those written out.
- A level is shown as its word, `domain`; `linter` writes it in brackets after a layer, `` [domain]``.
- `NoLevel` is the level's own answer of why. The spec holds it in its refusal of the line:
  `` `core` is no level: std, external, domain, entrypoint, the most general first ``.
- A doc line begins with `//!` at its very first character. A line ends at `\n`, and a `\r` before that is part of
  the break. Only one space after `//!` is taken off; a tab after it is kept. `//!` alone is an empty line of the
  doc.
