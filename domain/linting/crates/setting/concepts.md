# Concepts: a line of the spec, and what it says to its reader

A line is a form, the `Setting` its reader is given. Its reader asks for its parts, and each part is marked read as
it is given. When the reader is done, whatever was left unread is a `Refusal`.

The type of a line is `Setting`, not `Line`: `sdk` gives both to every rule, and its `Line` is already a line of a
source file. The spec reads its own words (`layer`, `rule`, `describe`…) through a `Setting` too, as a rule reads
its line: it makes one of each line, and refuses what it leaves unread in the same words.

What a file says of itself, which the spec and every rule need as well, is no line of the spec: it is its inner doc,
as syn reads it: in `sdk::about` for a rule, beside the `Glossary` for the spec.

## 1. The concepts

### What is written

| Concept | What it is | What it alone answers for | Holds | Can be asked | Needs |
|---|---|---|---|---|---|
| name | the first word of a line | how a refusal names its line | a `String`: `names` | — | — |
| key | the key of a property | how a property is named in a refusal | a `String`: `case` | — | — |
| `Float` | a number written with a point | being finite | a 64-bit float | `Float::new(number)` → one, or none when not finite; its number | — |
| `Value` | a value written in the spec | being exactly one of four kinds, KDL's but `#null` | `Integer` (64-bit signed), `Float`, `Text` or `Flag` | which it is; shown as the spec writes it: `3`, `0.5`, `"forty"`, `#true`; as JSON | `Float` |

A name and a key are their text: nobody asks more of them, and each refusal writes them in its own sentence.

### What a reader may want a value to be

The kind a reader wants is its own type, read through serde's `Deserialize`: `u32`, `usize`, `String`, `bool`, and
what reads itself from a text, as `text::Case` and the `each` rule's `Pattern` do by their `FromStr`. What may be
left out is an `Option` of it. Whether a value is of the kind is the type's answer, in serde's words. A new kind is
a new type that is `Deserialize`; nothing here changes.

### What can go wrong

`Fault`: what is wrong in a line, before the line is named. It alone answers for the words of each refusal: it is
shown as what is said after the line's name. It needs `Value`, and serde's error. Exactly one of these:

| Fault | Holds | Told, of `` `x` `` |
|---|---|---|
| `NotText` | the value found | `` `x`: expected text, found 3 `` |
| `NotOneArgument` | — | `` `x` takes one argument `` |
| `WrongKind` | the key, and serde's error | `` `x`: `max` is something else: invalid type: string "forty", expected u32 `` |
| `MissingProperty` | the key | ``` `x` takes `max=` ``` |
| `UnreadArgument` | the first argument | `` `x` takes no argument: 3 `` |
| `UnreadProperty` | the key of the first unread | ``` `x` has no property `cas` ``` |
| `UnreadLine` | the name of the first line inside | ``` `x` has nothing inside it, not `except` ``` |

`Refusal`: what the person who wrote the spec is told of one line. It holds the line's name and a `Fault`, and is
shown as one sentence: the name, then the fault's words. It carries no line number: the spec writes that before it.
`sdk`'s refusal, any sentence a rule says, takes one as its sentence. It needs `Fault`.

### Entities, each with what of it was read

What was read is the state here. A part is marked `asked` when its reader asks for it; once set it is never taken
back. The mark is std's `OnceLock<()>`, with no type of its own: a `OnceLock`, as the spec's checks, which hold
their lines, are shared by threads; it is never written into text, so a line read back from text has read nothing. Two lines written the same are still two lines, each read
on its own.

- **`Arguments`**: the values written after a line's name, read as a whole. It holds them in order, and whether they were `asked`.
  Every ask reads all of them, even an ask that is then refused. It is asked `values()` → the values;
  `texts()` → the texts, or `NotText` with the first that is not one; `one()` → the one text, `NotText`, or
  `NotOneArgument`, kind judged before count; `unread()` → the first argument if never asked, or none. It needs
  `Value` and `Fault`.
- **`Property`**: the value written after a key. It holds a `Value`, and whether it was `asked`. It is asked `read::<T>()` → the
  value as a `T`, or serde's error, reading it either way; `is_read()`. It needs `Value`.
- **`PropertyMap`**: the properties written on a line, by key. It is asked `get::<T>(key)` → the `T`;
  `MissingProperty` when not written and `T` takes nothing (an `Option` takes nothing, as `None`); or `WrongKind`.
  Asking for a key not written reads nothing. `unread()` → the key of a property not read: the first by key, the
  same each time. It needs `Property` and `Fault`.
- **`Setting`**: one line of the spec, as written. It alone answers for the line as a whole: it names each fault of
  its parts in a `Refusal`, and is what is written as text. It holds a name, `Arguments`, a `PropertyMap`, the lines
  inside in order, and `inside_asked`: whether the lines inside were asked for. It is asked:
  - `name()`;
  - `arguments()`, `texts()`, `argument()`, `property::<T>(key)`: its parts' answers, each fault a refusal of its
    name;
  - `inside()` → the lines inside, in order, reading only that they were asked for;
  - `unread()` → the first refusal of what was never read, or none.

  It is `Serialize` and `Deserialize`, which is its text. It needs `Arguments`, `PropertyMap`, `Value`,
  `Fault`, `Refusal`, and `Setting` for the lines inside.

## 2. How the smaller make the larger

```
Setting
├── name
├── Arguments ── Value*, asked
├── PropertyMap ── key → Property ── Value, asked
├── Setting*                             (inside: a line is made of smaller lines, a tree)
└── inside_asked                         (whether the lines inside were asked for)
Refusal ── name, Fault
Fault ── Value, key, serde's error
```

## 3. The order

| Layer | Concepts | Uses |
|---|---|---|
| 0 | `Float` | nothing |
| 1 | `Value` | `Float` |
| 2 | `Fault` | `Value` |
| 3 | `Refusal`, `Arguments`, `Property` | `Refusal`: `Fault`. `Arguments`: `Value`, `Fault`. `Property`: `Value` |
| 4 | `PropertyMap` | `Property`, `Fault` |
| 5 | `Setting` | layers 0–4, and the lines inside |

Every need points to a lower layer. `Arguments`, `Property` and `PropertyMap` do not know the line they belong to:
they give a `Fault`, or serde's error, and the `Setting` names it. The one self-reference is a `Setting` holding the
lines inside it: a tree, one concept.

Modules, none needing one above it: `float`; `value`; `fault`; `refusal`; `arguments`, `property`,
`properties` (`PropertyMap`), `setting`. A float is a kind of value, and a fault the part of a refusal that has no
name yet, but each is used beyond it, a `Float` by the spec crate, a `Fault` by `Arguments` and `PropertyMap`: so
each is beside it, and `Arguments` and `PropertyMap` reach no `refusal`.

## 4. Main flows

```
a reader reads its line                          -- names case="snake" max=40
  case: Option<Case> = setting.property("case")? -- snake | none | refusal
  max: u32 = setting.property("max")?            -- 40 | refusal
  for inner in setting.inside(): read inner      -- each the same way
whoever holds the line, once the reader is done:
  setting.unread()                               -- none, or the one refusal told

setting.property::<T>(key):
  properties.get::<T>(key)
    p = the property at key          or   -> T from nothing (None), or MissingProperty(key)
    p.read::<T>()
      mark p read
      T from p's value, by serde     or   -> WrongKind(key, serde's error)
  a fault f                               -> Refusal(name, f)

setting.texts():                                 -- avoids "a" "b"
  arguments.texts()
    mark all read
    the first that is not a Text v        -> NotText(v)
    the texts
  a fault f                               -> Refusal(name, f)

setting.argument():                              -- returns "Result"
  arguments.one()
    arguments.texts()                     -> NotText(v), as above
    count is not 1                        -> NotOneArgument
    the text
  a fault f                               -> Refusal(name, f)

setting.arguments():
  arguments.values()
    mark all read
    the values, as written

setting.unread():
  arguments.unread() is a                 -> Refusal(name, UnreadArgument(a))
  properties.unread() is k                -> Refusal(name, UnreadProperty(k))
    the first by key that is not read
  inside never asked, first is l          -> Refusal(name, UnreadLine(l's name))
  for inner in inside, in order:             -- reached only when asked, or none inside
     inner.unread() is r                  -> r
  none

the spec reads one of its own lines              -- language "rust"
  node.read(reader), or node.read_own(reader)    -- with every line inside, or with none
    setting = node.setting(keep)          -- a check keeps all but its `except` lines
    reader(setting)                       -- asks it as a rule would
    setting.unread() is r                 -> the spec's refusal of the line, saying r

running a rule apart:
  host: t = serde_json::to_string(setting)
  rule: setting = serde_json::from_str(t)    -- has read nothing
        check(setting, …);  setting.unread()
```

`unread` ends: a line is a finite tree, and each step goes one line down. Nothing here is a fixpoint.

## 5. Where the cases differ

**What a reader wants.** It is open: any type that is `Deserialize`. A reader that wants a text in a form of its
own (a case, a pattern) gives its type a `FromStr`, and a `Deserialize` by it; then its fault is told with the line
and the key like any other.

**`Value`.** It is closed: these four are what the spec writes. It is read back from JSON trying an integer first,
as a float would take `3` too. A fifth would be added to `Value`, to how it is shown and to its JSON, and to the
spec, which reads KDL into it.

**`Fault`.** It is closed: one case each, each with its own words, in one place. A new fault is one
more case and its sentence; nothing that makes the others changes.

## Decided

- Whoever holds the line when the reader is done asks `unread`. For a rule run apart, that is `sdk`, on the rule's
  side, which read the line back. For a line of the spec's own, it is the spec.
- When several properties were not read, the one told is the first by key: the properties are kept by key, and
  the requirement asks one, the same each time.
- Asking for the lines inside reads only that they were asked for. Every line inside is given; none is chosen.
- The lines inside are the `Setting`'s own list and `inside_asked`, not a type of their own as `Arguments` are: that type
  would hold `Setting`s and be held by one, a circle between two files.
- The properties are a `PropertyMap`, not `Properties`: a type that wraps a map is named for what it holds, with
  `Map`, as it is asked by a key. Its file is `properties.rs`, as a file's name is one word.
- `argument()` judges kind before count, as `texts()` does and as a value of the wrong kind is wrong at any count:
  `returns 3 4` is `` `returns`: expected text, found 3 ``.
- A property not written, asked for as what may not be left out, names the key alone, as the requirement says:
  `` `lines` takes `max=` ``. Serde's words are told only of a value written of the wrong kind, and are the
  words of that refusal: `` `lines`: `max` is something else: invalid type: string "forty", expected u32 ``.
- The mark of a property is the property's own: it is set once the property is asked for by its key, whether
  it is then given or refused.
- What a part keeps of being read is std's `OnceLock<()>`, in a field that says what is marked: `asked`, and the
  `Setting`'s `inside_asked`. A type of its own, `Mark`, only named `get_or_init` and `get().is_some()` again, and
  its name was a question of its own (a mark of a line reads as a place or a quote); with no type there is no name
  to ask. Its holders say what it means in their own asks: `is_read()`, `unread()`.
- A value is shown as the spec writes it: yes or no as `#true` and `#false`, a text in double quotes and a number as
  JSON writes them, which for what the spec takes is as KDL writes them: `0.5`, `2.0`. A float is finite: the spec
  gives no number too large, and no `#inf`, `#-inf` or `#nan`.
- A float stays a kind of value though no reader asks for one: the spec writes `2.0`, and a rule that asks for a
  `u32` refuses it with serde's words, as it would a text. Without it the spec would refuse the line before any
  rule saw it, in other words.
- The text is the JSON serde makes of a `Setting`: `{"name", "arguments": [values], "properties": {key: value},
  "inside": [lines]}`. A text is a JSON string, an integer a JSON integer, a float a number with a point or an
  exponent, yes or no a boolean. It is not checked when read back, but for what a `Value` holds (a float is
  finite): the linter wrote it. Read back, a line has read nothing, and its name, arguments, properties and lines
  inside are those written out. The contract's field that carries it is still called `config`: rules built apart
  are bound to that name.
